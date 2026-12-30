import pytest

from changelog_from_git.commits import (
    OTHER_HEADING,
    STANDARD_TYPES,
    Commit,
    build_changelog,
    display_version,
    extract_breaking_note,
    normalise_tag_version,
    parse_commit,
)
from changelog_from_git.gitio import RawCommit


def raw(subject: str, body: str = "", short: str = "abc1234", name: str = "Taeyoon Kim", email: str = "kim@example.com"):
    return RawCommit(
        hash=short + "0" * 33,
        short_hash=short,
        author_name=name,
        author_email=email,
        date="2026-01-01",
        subject=subject,
        body=body,
    )


@pytest.mark.parametrize(
    ("subject", "ctype", "scope", "desc", "bang"),
    [
        ("feat: add thing", "feat", None, "add thing", False),
        ("fix(parser): handle empty body", "fix", "parser", "handle empty body", False),
        ("feat(cli)!: rename flag", "feat", "cli", "rename flag", True),
        ("docs(readme): Document usage", "docs", "readme", "Document usage", False),
        ("perf: 25% faster", "perf", None, "25% faster", False),
    ],
)
def test_parse_conventional_header(subject, ctype, scope, desc, bang):
    commit = parse_commit(raw(subject))
    assert commit.conventional is True
    assert commit.type == ctype
    assert commit.scope == scope
    assert commit.description == desc
    assert commit.bang is bang
    assert commit.known_type is (ctype in STANDARD_TYPES)


@pytest.mark.parametrize(
    "subject",
    [
        "Badly formatted commit message",
        "feat:missing space",
        "feat(api): ",
        "feat(): empty scope",
        "feat(api) : spaced colon",
        ": leading colon",
        "feat(api)(x): double scope",
        "Merge branch 'main' into feature",
    ],
)
def test_parse_non_conventional(subject):
    commit = parse_commit(raw(subject))
    assert commit.conventional is False
    assert commit.type is None
    assert commit.scope is None
    assert commit.description == subject
    assert commit.breaking is False
    assert commit.section == OTHER_HEADING


def test_parse_unknown_type_is_conventional_but_not_known():
    commit = parse_commit(raw("wip(api): draft limiter"))
    assert commit.conventional is True
    assert commit.type == "wip"
    assert commit.known_type is False
    assert commit.section == OTHER_HEADING


def test_parse_uppercase_type_is_not_known():
    commit = parse_commit(raw("Feat: add thing"))
    assert commit.conventional is True
    assert commit.known_type is False


def test_parse_bang_makes_breaking_without_note():
    commit = parse_commit(raw("feat(cli)!: rename flag"))
    assert commit.breaking is True
    assert commit.breaking_note is None


@pytest.mark.parametrize(
    ("body", "expected"),
    [
        ("BREAKING CHANGE: use --output instead.", "use --output instead."),
        ("BREAKING-CHANGE: hyphen variant", "hyphen variant"),
        ("some body\n\nBREAKING CHANGE: first line\ncontinued line\n\nmore", "first line continued line"),
        ("BREAKING CHANGE: before\nRefs: #12", "before"),
        ("BREAKING CHANGE: text\nSigned-off-by: Ada <ada@example.com>\nmore", "text"),
        ("just a body without footer", None),
        ("", None),
        ("breaking change: lowercase is not a footer", None),
    ],
)
def test_extract_breaking_note(body, expected):
    assert extract_breaking_note(body) == expected


def test_footer_only_breaking():
    commit = parse_commit(raw("feat(config): load toml", body="BREAKING CHANGE: config.yaml is no longer read."))
    assert commit.breaking is True
    assert commit.bang is False
    assert commit.breaking_note == "config.yaml is no longer read."


def test_non_conventional_with_breaking_footer_is_breaking():
    commit = parse_commit(raw("big rewrite", body="BREAKING CHANGE: everything moved."))
    assert commit.conventional is False
    assert commit.breaking is True
    assert commit.breaking_note == "everything moved."


def _commit(subject: str, short: str, *, name: str = "Taeyoon Kim", email: str = "kim@example.com", body: str = ""):
    return parse_commit(raw(subject, body=body, short=short, name=name, email=email))


def build(commits, **overrides):
    defaults = {
        "document": "changelog",
        "repo": ".",
        "from_ref": "v0.1.0",
        "from_sha": "1111111",
        "to_ref": "HEAD",
        "to_sha": "2222222",
        "version": "1.0.0",
        "tag": "v1.0.0",
        "date": "2026-01-10",
        "compare_url": None,
        "repository_url": None,
    }
    defaults.update(overrides)
    return build_changelog(commits, **defaults)


def test_build_changelog_groups_sections_and_other():
    commits = [
        _commit("chore: bootstrap", "0000001"),
        _commit("feat(api): add endpoint", "0000002"),
        _commit("feat(core): add model", "0000003"),
        _commit("fix: null check", "0000004"),
        _commit("fix(api): bad input", "0000005"),
        _commit("perf: faster", "0000006"),
        _commit("refactor(core): extract", "0000007"),
        _commit("docs: readme", "0000008"),
        _commit("test: fixtures", "0000009"),
        _commit("ci: matrix", "0000010"),
        _commit("build: wheel", "0000011"),
        _commit("revert: undo", "0000012"),
        _commit("wip: unknown type", "0000013"),
        _commit("stray message", "0000014"),
    ]
    changelog = build(commits)
    headings = [section.heading for section in changelog.sections]
    assert headings == [
        "Added",
        "Changed",
        "Performance",
        "Fixed",
        "Documentation",
        "Tests",
        "Build & CI",
        "Chores",
        "Reverted",
    ]
    added = next(section for section in changelog.sections if section.heading == "Added")
    # scope grouping: scope-less first, then alphabetical scope
    assert [c.description for c in added.commits] == ["add endpoint", "add model"]
    fixed = next(section for section in changelog.sections if section.heading == "Fixed")
    assert [c.description for c in fixed.commits] == ["null check", "bad input"]
    assert [c.subject for c in changelog.other] == ["wip: unknown type", "stray message"]


def test_build_changelog_breaking_is_separated_from_sections():
    commits = [
        _commit("feat(cli)!: rename flag", "0000001", body="BREAKING CHANGE: use --output."),
        _commit("feat(api): add endpoint", "0000002"),
    ]
    changelog = build(commits)
    assert [c.description for c in changelog.breaking] == ["rename flag"]
    added = next(section for section in changelog.sections if section.heading == "Added")
    assert [c.description for c in added.commits] == ["add endpoint"]


def test_build_changelog_contributors_dedupe_and_sort():
    commits = [
        _commit("feat: a", "0000001", name="Taeyoon Kim", email="kim@example.com"),
        _commit("feat: b", "0000002", name="Ada Lovelace", email="ada@example.com"),
        _commit("feat: c", "0000003", name="Taeyoon Kim", email="KIM@example.com"),
        _commit("feat: d", "0000004", name="Ada Lovelace", email="ada@example.com"),
        _commit("feat: e", "0000005", name="Grace Hopper", email="grace@example.com"),
    ]
    changelog = build(commits)
    assert [(c.name, c.commits) for c in changelog.contributors] == [
        ("Ada Lovelace", 2),
        ("Taeyoon Kim", 2),
        ("Grace Hopper", 1),
    ]
    kim = next(c for c in changelog.contributors if c.name == "Taeyoon Kim")
    assert kim.email == "kim@example.com"


def test_build_changelog_summary():
    commits = [
        _commit("feat: a", "0000001"),
        _commit("feat(cli)!: b", "0000002", body="BREAKING CHANGE: x"),
        _commit("fix: c", "0000003"),
        _commit("stray message", "0000004"),
    ]
    summary = build(commits).summary()
    assert summary == {
        "commits": 4,
        "conventional": 3,
        "non_conventional": 1,
        "breaking": 1,
        "contributors": 1,
        "by_type": {"feat": 2, "fix": 1},
    }


def test_build_changelog_empty():
    changelog = build([])
    assert changelog.commits == ()
    assert changelog.breaking == ()
    assert changelog.sections == ()
    assert changelog.other == ()
    assert changelog.contributors == ()
    assert changelog.summary()["commits"] == 0


def test_title_unreleased_without_version():
    assert build([], version=None, tag=None).title == "Unreleased"
    assert build([]).title == "1.0.0"


def test_display_version_and_normalise_tag():
    assert display_version("1.2.0") == "1.2.0"
    assert display_version("v1.2.0") == "v1.2.0"
    assert display_version("  ") is None
    assert display_version(None) is None
    assert normalise_tag_version("v1.2.0") == "1.2.0"
    assert normalise_tag_version("1.2.0") == "1.2.0"
    assert normalise_tag_version("release-2026") == "release-2026"
    assert normalise_tag_version("vnext") == "vnext"


def test_commit_to_dict_shape():
    commit = parse_commit(raw("feat(api)!: add thing", body="BREAKING CHANGE: note"))
    data = commit.to_dict()
    assert data["hash"] == "abc1234" + "0" * 33
    assert data["short_hash"] == "abc1234"
    assert data["type"] == "feat"
    assert data["scope"] == "api"
    assert data["breaking"] is True
    assert data["breaking_note"] == "note"
    assert data["description"] == "add thing"
    assert data["subject"] == "feat(api)!: add thing"
    assert data["author"] == {"name": "Taeyoon Kim", "email": "kim@example.com"}
    assert data["date"] == "2026-01-01"


def test_commit_section_property_for_known_types():
    commit = parse_commit(raw("fix: x"))
    assert isinstance(commit, Commit)
    assert commit.section == "Fixed"
