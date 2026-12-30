import json

import pytest

from changelog_from_git.commits import STANDARD_TYPES, parse_commit
from changelog_from_git.gitio import RawCommit
from changelog_from_git.lint import (
    lint_commit,
    lint_commits,
    parse_allowed_types,
    render_lint,
    render_lint_json,
    render_lint_text,
)

ALLOWED = frozenset(STANDARD_TYPES)


def make(subject: str, body: str = "", short: str = "abc1234"):
    return parse_commit(
        RawCommit(
            hash=short + "0" * 33,
            short_hash=short,
            author_name="Taeyoon Kim",
            author_email="kim@example.com",
            date="2026-01-01",
            subject=subject,
            body=body,
        )
    )


def codes(subject: str, body: str = "", allowed: frozenset[str] = ALLOWED) -> list[str]:
    return [issue.code for issue in lint_commit(make(subject, body), allowed)]


@pytest.mark.parametrize(
    ("subject", "body"),
    [
        ("feat: add thing", ""),
        ("fix(parser): handle empty body", ""),
        ("feat(cli)!: rename flag", "BREAKING CHANGE: use --output instead."),
        ("perf: 25% faster", ""),
        ("docs(readme): document exit codes", ""),
        ("chore(deps): bump tooling", ""),
        ("feat(config): load toml", "BREAKING CHANGE: config.yaml is gone."),
    ],
)
def test_valid_commits_pass(subject, body):
    assert codes(subject, body) == []


def test_non_conventional_is_l001():
    assert codes("Badly formatted commit message") == ["L001"]
    assert codes("feat:missing space") == ["L001"]
    assert codes("feat(): empty scope") == ["L001"]


def test_unknown_type_is_l002():
    assert codes("wip: draft") == ["L002"]
    assert codes("Feat: uppercase") == ["L002"]
    assert codes("fix: thing", allowed=frozenset({"feat"})) == ["L002"]


def test_header_length_is_l003():
    assert codes("feat: " + "x" * 94) == []  # exactly 100 chars
    assert codes("feat: " + "x" * 95) == ["L003"]  # 101 chars


def test_trailing_period_is_l004():
    assert codes("fix: thing.") == ["L004"]
    assert codes("fix: thing. more text") == []
    assert codes("fix: thing") == []


def test_bang_without_footer_is_l005():
    assert codes("feat!: drop python 3.8") == ["L005"]
    assert codes("feat!: drop python 3.8", "BREAKING CHANGE: python 3.8 is unsupported.") == []
    assert codes("feat: drop python 3.8", "BREAKING CHANGE: python 3.8 is unsupported.") == []


def test_multiple_issues_in_one_commit():
    assert codes("wip: thing.") == ["L002", "L004"]


def test_default_allowed_types_contains_standard_types():
    assert parse_allowed_types(None) == frozenset(STANDARD_TYPES)
    assert parse_allowed_types("") == frozenset(STANDARD_TYPES)
    assert len(STANDARD_TYPES) == 11


def test_custom_allowed_types():
    assert parse_allowed_types("feat, fix , deps") == frozenset({"feat", "fix", "deps"})


def test_lint_commits_summary_and_by_code():
    commits = [
        make("feat: one", short="1111111"),
        make("fix: two.", short="2222222"),
        make("bad message", short="3333333"),
        make("wip: three", short="4444444"),
    ]
    result = lint_commits(commits, ALLOWED, range_from="v0.1.0", range_to="HEAD")
    assert result.checked == 4
    assert result.passed == 1
    assert result.failed == 3
    assert result.violations == 3
    assert result.ok() is False
    assert result.by_code() == {"L001": 1, "L002": 1, "L004": 1}
    assert result.summary() == {
        "checked": 4,
        "passed": 1,
        "failed": 3,
        "violations": 3,
        "by_code": {"L001": 1, "L002": 1, "L004": 1},
    }


def test_lint_commits_all_pass():
    commits = [make("feat: one"), make("fix: two")]
    result = lint_commits(commits, ALLOWED, range_from=None, range_to="HEAD")
    assert result.ok() is True
    assert result.by_code() == {}


def test_lint_commits_empty():
    result = lint_commits([], ALLOWED, range_from=None, range_to="HEAD")
    assert result.checked == 0
    assert result.ok() is True
    text = render_lint_text(result)
    assert "Result: PASS — 0 commit(s) follow Conventional Commits" in text


def test_render_lint_text_fail():
    commits = [make("feat: one", short="1111111"), make("Bad message", short="2222222")]
    result = lint_commits(commits, ALLOWED, range_from="v0.1.0", range_to="HEAD")
    text = render_lint_text(result)
    assert "changelog-from-git lint — v0.1.0..HEAD (2 commits)" in text
    assert "1111111  PASS  feat: one" in text
    assert "2222222  FAIL  L001  header does not match `type(scope)!: description` — Bad message" in text
    assert "commits checked : 2" in text
    assert "passed          : 1" in text
    assert "failed          : 1" in text
    assert "violations      : 1 (L001 1)" in text
    assert "Result: FAIL — 1 commit(s) with 1 violation(s)" in text


def test_render_lint_text_pass():
    commits = [make("feat: one"), make("fix(api): two")]
    result = lint_commits(commits, ALLOWED, range_from=None, range_to="HEAD")
    text = render_lint_text(result)
    assert "changelog-from-git lint — beginning..HEAD (2 commits)" in text
    assert "violations      : 0" in text
    assert "Result: PASS — 2 commit(s) follow Conventional Commits" in text


def test_render_lint_text_clips_long_subject():
    subject = "feat: " + "x" * 120
    result = lint_commits([make(subject)], ALLOWED, range_from=None, range_to="HEAD")
    text = render_lint_text(result)
    assert "..." in text
    assert subject not in text


def test_render_lint_json():
    commits = [make("feat: one", short="1111111"), make("Bad message", short="2222222")]
    result = lint_commits(commits, ALLOWED, range_from="v0.1.0", range_to="HEAD")
    data = json.loads(render_lint_json(result))
    assert data["tool"] == "changelog-from-git"
    assert data["document"] == "lint"
    assert data["range"] == {"from": "v0.1.0", "to": "HEAD"}
    assert data["passed"] is False
    assert data["summary"]["checked"] == 2
    assert data["commits"][0]["passed"] is True
    assert data["commits"][0]["issues"] == []
    assert data["commits"][1]["short_hash"] == "2222222"
    assert data["commits"][1]["issues"] == [
        {"code": "L001", "message": "header does not match `type(scope)!: description`"}
    ]


def test_render_lint_dispatch():
    result = lint_commits([make("feat: one")], ALLOWED, range_from=None, range_to="HEAD")
    assert render_lint(result, "text") == render_lint_text(result)
    assert render_lint(result, "json") == render_lint_json(result)
