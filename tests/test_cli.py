import json

import pytest
from helpers import add_commit, build_sample_repo, init_repo

from changelog_from_git import __version__
from changelog_from_git.cli import main


def run(argv, capsys):
    code = main(argv)
    captured = capsys.readouterr()
    return code, captured.out, captured.err


def test_version_subcommand(capsys):
    code, out, err = run(["version"], capsys)
    assert code == 0
    assert out == f"changelog-from-git {__version__}\n"
    assert err == ""


def test_version_flag(capsys):
    with pytest.raises(SystemExit) as exc:
        main(["--version"])
    assert exc.value.code == 0
    assert __version__ in capsys.readouterr().out


def test_unknown_subcommand_is_argparse_error():
    with pytest.raises(SystemExit) as exc:
        main(["bogus"])
    assert exc.value.code == 2


def test_no_subcommand_is_argparse_error():
    with pytest.raises(SystemExit) as exc:
        main([])
    assert exc.value.code == 2


def test_invalid_format_is_argparse_error(tmp_path):
    repo = build_sample_repo(tmp_path / "repo")
    with pytest.raises(SystemExit) as exc:
        main(["generate", str(repo), "--format", "yaml"])
    assert exc.value.code == 2


def test_generate_default_markdown(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, err = run(["generate", str(repo), "--from", "v0.1.0"], capsys)
    assert code == 0
    assert err == ""
    assert out.startswith("# Changelog\n\n## [0.2.0] - 2026-01-09\n")
    assert "### ⚠ BREAKING CHANGES" in out
    assert "### Added" in out
    assert "### Other Changes" in out
    assert "**5 commits · 2 contributors · 1 breaking change**" in out


def test_generate_auto_detects_previous_tag(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code_auto, out_auto, _ = run(["generate", str(repo)], capsys)
    code_explicit, out_explicit, _ = run(["generate", str(repo), "--from", "v0.1.0"], capsys)
    assert code_auto == code_explicit == 0
    assert out_auto == out_explicit


def test_generate_to_old_tag_has_no_previous_tag(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, _ = run(["generate", str(repo), "--to", "v0.1.0"], capsys)
    assert code == 0
    assert "## [0.1.0] - 2026-01-03" in out
    assert "**3 commits · 2 contributors · 0 breaking changes**" in out
    assert "- bootstrap" in out
    assert "BREAKING CHANGES" not in out


def test_generate_version_override(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, _ = run(["generate", str(repo), "--from", "v0.1.0", "--version", "9.9.9"], capsys)
    assert code == 0
    assert "## [9.9.9] - 2026-01-09" in out


def test_generate_unreleased_when_head_is_untagged(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    add_commit(repo, "feat: after the tag", date="2026-01-11T09:00:00+09:00")
    code, out, _ = run(["generate", str(repo), "--from", "v0.2.0"], capsys)
    assert code == 0
    assert "## [Unreleased]" in out
    assert "- after the tag" in out


def test_generate_json(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, _ = run(["generate", str(repo), "--from", "v0.1.0", "--to", "HEAD", "--format", "json"], capsys)
    data = json.loads(out)
    assert code == 0
    assert data["document"] == "changelog"
    assert data["repo"] == str(repo)
    assert data["range"]["from"] == "v0.1.0"
    assert data["range"]["to"] == "HEAD"
    assert len(data["range"]["to_sha"]) == 40
    assert data["release"] == {"version": "0.2.0", "tag": "v0.2.0", "title": "0.2.0", "date": "2026-01-09"}
    assert data["summary"] == {
        "commits": 5,
        "conventional": 4,
        "non_conventional": 1,
        "breaking": 1,
        "contributors": 2,
        "by_type": {"docs": 1, "feat": 2, "fix": 1},
    }
    assert [c["description"] for c in data["breaking"]] == ["rename --out to --output"]
    assert [s["heading"] for s in data["sections"]] == ["Added", "Fixed", "Documentation"]
    assert [c["subject"] for c in data["other"]] == ["bad commit message"]
    assert data["links"] == {"repository": None, "compare": None}


def test_generate_text(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, _ = run(["generate", str(repo), "--from", "v0.1.0", "--format", "text"], capsys)
    assert code == 0
    assert out.startswith("Release 0.2.0 (2026-01-09)\n")
    assert "BREAKING CHANGES" in out
    assert "ADDED" in out
    assert "CONTRIBUTORS" in out


def test_generate_group_by_scope(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, _ = run(["generate", str(repo), "--from", "v0.1.0", "--group-by", "scope"], capsys)
    assert code == 0
    assert "#### api" in out
    assert "#### general" in out


def test_generate_output_file(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    out_file = tmp_path / "out" / "CHANGELOG.md"
    code, out, err = run(["generate", str(repo), "--from", "v0.1.0", "--output", str(out_file)], capsys)
    assert code == 0
    assert out == ""
    assert f"wrote {out_file}" in err
    assert out_file.read_text(encoding="utf-8").startswith("# Changelog")


def test_generate_output_to_directory_is_error_two(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, err = run(["generate", str(repo), "--output", str(tmp_path)], capsys)
    assert code == 2
    assert "cannot write" in err


def test_generate_empty_range(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, _ = run(["generate", str(repo), "--from", "HEAD", "--to", "HEAD"], capsys)
    assert code == 0
    assert "_No commits in range._" in out


def test_release_notes_markdown(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, _ = run(["release-notes", str(repo), "--from", "v0.1.0"], capsys)
    assert code == 0
    assert out.startswith("## v0.2.0 — 2026-01-09\n")
    assert "**5 commits · 2 contributors · 1 breaking change** · range `v0.1.0`...`HEAD`" in out
    assert "### ⚠️ Breaking Changes" in out
    assert "### ✨ Added" in out
    assert "**Range**: `v0.1.0`...`HEAD`" in out


def test_release_notes_with_github_remote(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo", remote="https://github.com/acme/demo.git")
    code, out, _ = run(["release-notes", str(repo), "--from", "v0.1.0"], capsys)
    assert code == 0
    assert "**Full Changelog**: https://github.com/acme/demo/compare/v0.1.0...HEAD" in out
    assert "](https://github.com/acme/demo/commit/" in out
    assert "**Range**" not in out


def test_release_notes_json_document_kind(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, _ = run(["release-notes", str(repo), "--from", "v0.1.0", "--format", "json"], capsys)
    data = json.loads(out)
    assert code == 0
    assert data["document"] == "release-notes"


def test_release_notes_version_override_heading(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, _ = run(["release-notes", str(repo), "--from", "v0.1.0", "--version", "1.0.0"], capsys)
    assert code == 0
    assert out.startswith("## v1.0.0 — 2026-01-09\n")


def test_release_notes_output_file(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    out_file = tmp_path / "notes.md"
    code, out, err = run(["release-notes", str(repo), "--from", "v0.1.0", "--output", str(out_file)], capsys)
    assert code == 0
    assert out == ""
    assert str(out_file) in err
    assert out_file.read_text(encoding="utf-8").startswith("## v0.2.0")


def test_lint_pass(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, _ = run(["lint", str(repo), "--to", "v0.1.0"], capsys)
    assert code == 0
    assert "Result: PASS — 3 commit(s) follow Conventional Commits" in out
    assert "PASS  chore: bootstrap" in out


def test_lint_fail(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, err = run(["lint", str(repo), "--from", "v0.1.0"], capsys)
    assert code == 1
    assert err == ""
    assert "changelog-from-git lint — v0.1.0..HEAD (5 commits)" in out
    assert "FAIL  L004" in out
    assert "FAIL  L001  header does not match" in out
    assert "commits checked : 5" in out
    assert "passed          : 3" in out
    assert "failed          : 2" in out
    assert "violations      : 2 (L001 1, L004 1)" in out
    assert "Result: FAIL — 2 commit(s) with 2 violation(s)" in out


def test_lint_json(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, _ = run(["lint", str(repo), "--from", "v0.1.0", "--format", "json"], capsys)
    data = json.loads(out)
    assert code == 1
    assert data["document"] == "lint"
    assert data["range"] == {"from": "v0.1.0", "to": "HEAD"}
    assert data["passed"] is False
    assert data["summary"]["checked"] == 5
    assert len(data["commits"]) == 5


def test_lint_custom_types(tmp_path, capsys):
    repo = init_repo(tmp_path / "custom")
    add_commit(repo, "feat: base", date="2026-01-01T09:00:00+09:00")
    add_commit(repo, "deps: bump tooling", date="2026-01-02T09:00:00+09:00")
    code, out, _ = run(["lint", str(repo)], capsys)
    assert code == 1
    assert "L002" in out
    code, out, _ = run(["lint", str(repo), "--types", "feat,deps"], capsys)
    assert code == 0
    assert "Result: PASS" in out


def test_lint_output_file(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    out_file = tmp_path / "lint.txt"
    code, out, err = run(["lint", str(repo), "--from", "v0.1.0", "--output", str(out_file)], capsys)
    assert code == 1
    assert out == ""
    assert str(out_file) in err
    assert "Result: FAIL" in out_file.read_text(encoding="utf-8")


def test_missing_repo_path_is_error_two(tmp_path, capsys):
    code, out, err = run(["generate", str(tmp_path / "does-not-exist")], capsys)
    assert code == 2
    assert out == ""
    assert "repository path not found" in err


def test_not_a_git_repo_is_error_two(tmp_path, capsys):
    plain = tmp_path / "plain"
    plain.mkdir()
    code, out, err = run(["generate", str(plain)], capsys)
    assert code == 2
    assert "not a git repository" in err


def test_unknown_from_ref_is_error_two(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, err = run(["generate", str(repo), "--from", "v9.9.9"], capsys)
    assert code == 2
    assert out == ""
    assert "unknown revision: v9.9.9" in err


def test_unknown_to_ref_is_error_two(tmp_path, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    code, out, err = run(["lint", str(repo), "--to", "nope"], capsys)
    assert code == 2
    assert "unknown revision: nope" in err


def test_repo_path_defaults_to_cwd(tmp_path, monkeypatch, capsys):
    repo = build_sample_repo(tmp_path / "repo")
    monkeypatch.chdir(repo)
    code, out, _ = run(["generate", "--from", "v0.1.0", "--format", "json"], capsys)
    data = json.loads(out)
    assert code == 0
    assert data["repo"] == "."
