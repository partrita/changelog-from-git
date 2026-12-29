"""Commit message linting against the Conventional Commits specification."""

from __future__ import annotations

import json
from dataclasses import dataclass

from . import __version__
from .commits import STANDARD_TYPES, Commit

MAX_HEADER_LENGTH = 100
SUBJECT_CLIP = 72


@dataclass(frozen=True)
class LintIssue:
    """One lint violation."""

    code: str
    message: str

    def to_dict(self) -> dict[str, str]:
        return {"code": self.code, "message": self.message}


@dataclass(frozen=True)
class CommitLint:
    """Lint outcome for one commit."""

    commit: Commit
    issues: tuple[LintIssue, ...]

    @property
    def passed(self) -> bool:
        return not self.issues

    def to_dict(self) -> dict[str, object]:
        return {
            "hash": self.commit.hash,
            "short_hash": self.commit.short_hash,
            "subject": self.commit.subject,
            "conventional": self.commit.conventional,
            "passed": self.passed,
            "issues": [issue.to_dict() for issue in self.issues],
        }


@dataclass(frozen=True)
class LintResult:
    """Lint outcome for a commit range."""

    range_from: str | None
    range_to: str
    results: tuple[CommitLint, ...]

    @property
    def checked(self) -> int:
        return len(self.results)

    @property
    def failed(self) -> int:
        return sum(1 for result in self.results if not result.passed)

    @property
    def passed(self) -> int:
        return self.checked - self.failed

    @property
    def violations(self) -> int:
        return sum(len(result.issues) for result in self.results)

    def ok(self) -> bool:
        return self.failed == 0

    def by_code(self) -> dict[str, int]:
        counts: dict[str, int] = {}
        for result in self.results:
            for issue in result.issues:
                counts[issue.code] = counts.get(issue.code, 0) + 1
        return dict(sorted(counts.items()))

    def summary(self) -> dict[str, object]:
        return {
            "checked": self.checked,
            "passed": self.passed,
            "failed": self.failed,
            "violations": self.violations,
            "by_code": self.by_code(),
        }


def parse_allowed_types(raw: str | None) -> frozenset[str]:
    """Parse `--types feat,fix,...`; defaults to the standard Conventional Commits types."""

    if raw is None or not raw.strip():
        return frozenset(STANDARD_TYPES)
    return frozenset(part.strip() for part in raw.split(",") if part.strip())


def lint_commit(commit: Commit, allowed_types: frozenset[str]) -> tuple[LintIssue, ...]:
    """Check one commit's header against the Conventional Commits rules."""

    if not commit.conventional:
        return (LintIssue("L001", "header does not match `type(scope)!: description`"),)
    issues: list[LintIssue] = []
    if commit.type not in allowed_types:
        allowed = ", ".join(sorted(allowed_types))
        issues.append(LintIssue("L002", f"type `{commit.type}` is not allowed (allowed: {allowed})"))
    if len(commit.subject) > MAX_HEADER_LENGTH:
        issues.append(
            LintIssue("L003", f"header is {len(commit.subject)} characters (max {MAX_HEADER_LENGTH})")
        )
    if commit.description.endswith("."):
        issues.append(LintIssue("L004", "description ends with a period"))
    if commit.bang and commit.breaking_note is None:
        issues.append(LintIssue("L005", "breaking change marked with `!` has no `BREAKING CHANGE:` footer"))
    return tuple(issues)


def lint_commits(
    commits: list[Commit],
    allowed_types: frozenset[str],
    *,
    range_from: str | None,
    range_to: str,
) -> LintResult:
    results = tuple(CommitLint(commit=commit, issues=lint_commit(commit, allowed_types)) for commit in commits)
    return LintResult(range_from=range_from, range_to=range_to, results=results)


def _clip(text: str, limit: int = SUBJECT_CLIP) -> str:
    if len(text) <= limit:
        return text
    return text[: limit - 3] + "..."


def render_lint_text(result: LintResult) -> str:
    start = result.range_from or "beginning"
    lines = [f"changelog-from-git lint — {start}..{result.range_to} ({result.checked} commits)", ""]
    for item in result.results:
        subject = _clip(item.commit.subject)
        if item.passed:
            lines.append(f"{item.commit.short_hash}  PASS  {subject}")
        else:
            codes = ",".join(issue.code for issue in item.issues)
            messages = "; ".join(issue.message for issue in item.issues)
            lines.append(f"{item.commit.short_hash}  FAIL  {codes}  {messages} — {subject}")
    lines.append("")
    lines.append("Summary")
    lines.append(f"  commits checked : {result.checked}")
    lines.append(f"  passed          : {result.passed}")
    lines.append(f"  failed          : {result.failed}")
    if result.violations:
        counts = ", ".join(f"{code} {count}" for code, count in result.by_code().items())
        lines.append(f"  violations      : {result.violations} ({counts})")
    else:
        lines.append("  violations      : 0")
    if result.ok():
        lines.append(f"Result: PASS — {result.checked} commit(s) follow Conventional Commits")
    else:
        lines.append(
            f"Result: FAIL — {result.failed} commit(s) with {result.violations} violation(s)"
        )
    return "\n".join(lines) + "\n"


def render_lint_json(result: LintResult) -> str:
    data = {
        "tool": "changelog-from-git",
        "version": __version__,
        "document": "lint",
        "range": {"from": result.range_from, "to": result.range_to},
        "passed": result.ok(),
        "summary": result.summary(),
        "commits": [item.to_dict() for item in result.results],
    }
    return json.dumps(data, ensure_ascii=False, indent=2) + "\n"


def render_lint(result: LintResult, fmt: str) -> str:
    if fmt == "json":
        return render_lint_json(result)
    return render_lint_text(result)
