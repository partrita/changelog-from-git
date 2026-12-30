import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EXAMPLES = ROOT / "examples"
OUTPUTS = ("CHANGELOG.sample.md", "release_notes.md", "report.json", "lint.txt")


def test_run_demo_reproduces_committed_examples(tmp_path):
    env = dict(os.environ)
    env["CHANGELOG_DEMO_OUT"] = str(tmp_path)
    env["CHANGELOG_FROM_GIT_BIN"] = f"{sys.executable} -m changelog_from_git"
    result = subprocess.run(
        ["bash", str(EXAMPLES / "run_demo.sh")],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode == 0, result.stderr
    for name in OUTPUTS:
        fresh = (tmp_path / name).read_text(encoding="utf-8")
        committed = (EXAMPLES / name).read_text(encoding="utf-8")
        assert fresh == committed, f"{name} is stale — rerun examples/run_demo.sh"


def test_committed_report_json_summary():
    data = json.loads((EXAMPLES / "report.json").read_text(encoding="utf-8"))
    assert data["repo"] == "."
    assert data["range"]["from"] == "v1.1.0"
    assert data["range"]["to"] == "HEAD"
    assert data["release"] == {"version": "1.2.0", "tag": "v1.2.0", "title": "1.2.0", "date": "2026-12-29"}
    assert data["summary"] == {
        "commits": 12,
        "conventional": 11,
        "non_conventional": 1,
        "breaking": 2,
        "contributors": 2,
        "by_type": {"chore": 1, "docs": 1, "feat": 4, "fix": 2, "perf": 1, "refactor": 1, "test": 1},
    }
    assert [c["description"] for c in data["breaking"]] == [
        "rename --out to --output",
        "load settings from TOML",
    ]
    assert [s["heading"] for s in data["sections"]] == [
        "Added",
        "Changed",
        "Performance",
        "Fixed",
        "Documentation",
        "Tests",
        "Chores",
    ]
    assert [c["subject"] for c in data["other"]] == ["Badly formatted commit message"]
    assert [c["name"] for c in data["contributors"]] == ["Taeyoon Kim", "Ada Lovelace"]


def test_committed_changelog_sample_contents():
    text = (EXAMPLES / "CHANGELOG.sample.md").read_text(encoding="utf-8")
    assert text.startswith("# Changelog\n\n## [1.2.0] - 2026-12-29\n")
    assert "### ⚠ BREAKING CHANGES" in text
    assert "**cli**: rename --out to --output" in text
    assert "the --out flag was removed; use --output instead." in text
    assert "### Added" in text
    assert "### Fixed" in text
    assert "### Other Changes" in text
    assert "### Contributors" in text
    assert "**12 commits · 2 contributors · 2 breaking changes**" in text


def test_committed_release_notes_contents():
    text = (EXAMPLES / "release_notes.md").read_text(encoding="utf-8")
    assert text.startswith("## v1.2.0 — 2026-12-29\n")
    assert "**12 commits · 2 contributors · 2 breaking changes** · range `v1.1.0`...`HEAD`" in text
    assert "### ⚠️ Breaking Changes" in text
    assert "### ✨ Added" in text
    assert "**Range**: `v1.1.0`...`HEAD`" in text
    assert "Full Changelog" not in text  # the demo repo has no remote


def test_committed_lint_contents():
    text = (EXAMPLES / "lint.txt").read_text(encoding="utf-8")
    assert "changelog-from-git lint — v1.1.0..HEAD (12 commits)" in text
    assert "FAIL  L001" in text
    assert "FAIL  L004" in text
    assert "commits checked : 12" in text
    assert "passed          : 10" in text
    assert "failed          : 2" in text
    assert "violations      : 2 (L001 1, L004 1)" in text
    assert "Result: FAIL — 2 commit(s) with 2 violation(s)" in text


def test_python_module_entrypoint():
    result = subprocess.run(
        [sys.executable, "-m", "changelog_from_git", "version"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode == 0
    assert result.stdout.startswith("changelog-from-git 0.1.0")
