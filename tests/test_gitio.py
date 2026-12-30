import pytest
from helpers import add_commit, add_empty_commit, add_remote, add_tag, build_sample_repo, git, init_repo

from changelog_from_git.errors import ChangelogError
from changelog_from_git.gitio import (
    GitHubLink,
    commit_date,
    ensure_repo,
    github_link,
    list_commits,
    previous_tag,
    recent_tags,
    resolve_ref,
    tags_at,
)


def test_ensure_repo_missing_path(tmp_path):
    with pytest.raises(ChangelogError, match="repository path not found"):
        ensure_repo(tmp_path / "nope")


def test_ensure_repo_file_path(tmp_path):
    file_path = tmp_path / "file.txt"
    file_path.write_text("x", encoding="utf-8")
    with pytest.raises(ChangelogError, match="not a directory"):
        ensure_repo(file_path)


def test_ensure_repo_not_git(tmp_path):
    plain = tmp_path / "plain"
    plain.mkdir()
    with pytest.raises(ChangelogError, match="not a git repository"):
        ensure_repo(plain)


def test_ensure_repo_accepts_git_dir(tmp_path):
    repo = init_repo(tmp_path / "repo")
    ensure_repo(repo)
    ensure_repo(repo)


def test_resolve_ref_head_and_tag(tmp_path):
    repo = build_sample_repo(tmp_path / "repo")
    head = resolve_ref(repo, "HEAD")
    assert len(head) == 40
    assert resolve_ref(repo, "v0.1.0") != head
    assert resolve_ref(repo, "main") == head


def test_resolve_ref_unknown(tmp_path):
    repo = build_sample_repo(tmp_path / "repo")
    with pytest.raises(ChangelogError, match="unknown revision: v9.9.9"):
        resolve_ref(repo, "v9.9.9")


def test_commit_date(tmp_path):
    repo = build_sample_repo(tmp_path / "repo")
    assert commit_date(repo, "HEAD") == "2026-01-09"


def test_list_commits_range_is_oldest_first(tmp_path):
    repo = build_sample_repo(tmp_path / "repo")
    commits = list_commits(repo, resolve_ref(repo, "v0.1.0"), resolve_ref(repo, "HEAD"))
    assert [c.subject for c in commits] == [
        "feat(cli)!: rename --out to --output",
        "feat(api): add json format",
        "docs: document lint exit codes",
        "bad commit message",
        "fix(api): escape pipe in cell.",
    ]
    assert commits[0].body == "BREAKING CHANGE: use --output instead."
    assert commits[1].author_name == "Ada Lovelace"
    assert commits[1].author_email == "ada@example.com"
    assert commits[1].date == "2026-01-06"


def test_list_commits_without_from_includes_everything(tmp_path):
    repo = build_sample_repo(tmp_path / "repo")
    commits = list_commits(repo, None, resolve_ref(repo, "HEAD"))
    assert len(commits) == 8
    assert commits[0].subject == "chore: bootstrap"


def test_list_commits_empty_range(tmp_path):
    repo = build_sample_repo(tmp_path / "repo")
    head = resolve_ref(repo, "HEAD")
    assert list_commits(repo, head, head) == []


def test_list_commits_excludes_merges(tmp_path):
    repo = init_repo(tmp_path / "merge-repo")
    add_empty_commit(repo, "feat: base", date="2026-01-01T09:00:00+09:00")

    git(repo, "checkout", "-q", "-b", "feature")
    add_empty_commit(repo, "feat: branch work", date="2026-01-02T09:00:00+09:00")
    git(repo, "checkout", "-q", "main")
    add_empty_commit(repo, "fix: main work", date="2026-01-03T09:00:00+09:00")
    git(
        repo,
        "merge",
        "-q",
        "--no-ff",
        "-m",
        "Merge branch 'feature'",
        "feature",
        env={
            "GIT_AUTHOR_DATE": "2026-01-04T09:00:00+09:00",
            "GIT_COMMITTER_DATE": "2026-01-04T09:00:00+09:00",
            "GIT_AUTHOR_NAME": "Taeyoon Kim",
            "GIT_AUTHOR_EMAIL": "kim@example.com",
            "GIT_COMMITTER_NAME": "Taeyoon Kim",
            "GIT_COMMITTER_EMAIL": "kim@example.com",
        },
    )
    commits = list_commits(repo, None, resolve_ref(repo, "HEAD"))
    assert [c.subject for c in commits] == ["feat: base", "feat: branch work", "fix: main work"]


def test_recent_tags_and_previous_tag(tmp_path):
    repo = build_sample_repo(tmp_path / "repo")
    tags = recent_tags(repo, resolve_ref(repo, "HEAD"))
    assert [tag.name for tag in tags] == ["v0.2.0", "v0.1.0"]
    previous = previous_tag(repo, resolve_ref(repo, "HEAD"))
    assert previous is not None
    assert previous.name == "v0.1.0"
    assert previous.commit == resolve_ref(repo, "v0.1.0")


def test_previous_tag_skips_tag_at_head(tmp_path):
    repo = build_sample_repo(tmp_path / "repo")
    assert previous_tag(repo, resolve_ref(repo, "v0.1.0")) is None


def test_previous_tag_without_tags(tmp_path):
    repo = init_repo(tmp_path / "no-tags")
    add_commit(repo, "feat: one")
    assert previous_tag(repo, resolve_ref(repo, "HEAD")) is None


def test_lightweight_tag_is_resolved_to_commit(tmp_path):
    repo = init_repo(tmp_path / "light")
    first = add_commit(repo, "feat: one")
    add_tag(repo, "v0.1.0", annotated=False, date="2026-01-02T09:00:00+09:00")
    add_commit(repo, "feat: two")
    tags = recent_tags(repo, resolve_ref(repo, "HEAD"))
    assert [(tag.name, tag.commit) for tag in tags] == [("v0.1.0", first)]


def test_tags_at_multiple_tags(tmp_path):
    repo = init_repo(tmp_path / "multi")
    add_commit(repo, "feat: one")
    add_tag(repo, "v1.0.0")
    add_tag(repo, "latest", annotated=False)
    assert tags_at(repo, resolve_ref(repo, "HEAD")) == ["latest", "v1.0.0"]


@pytest.mark.parametrize(
    ("url", "owner", "name"),
    [
        ("https://github.com/partrita/changelog-from-git.git", "partrita", "changelog-from-git"),
        ("https://github.com/partrita/changelog-from-git", "partrita", "changelog-from-git"),
        ("git@github.com:partrita/changelog-from-git.git", "partrita", "changelog-from-git"),
        ("ssh://git@github.com/partrita/changelog-from-git.git", "partrita", "changelog-from-git"),
    ],
)
def test_github_link_parses_remotes(tmp_path, url, owner, name):
    repo = init_repo(tmp_path / "remote")
    add_remote(repo, url)
    link = github_link(repo)
    assert link == GitHubLink(owner=owner, name=name)
    assert link.repository_url == f"https://github.com/{owner}/{name}"
    assert link.commit_url("abc") == f"https://github.com/{owner}/{name}/commit/abc"
    assert link.compare_url("v1.0.0", "HEAD") == f"https://github.com/{owner}/{name}/compare/v1.0.0...HEAD"


def test_github_link_none_for_other_remote(tmp_path):
    repo = init_repo(tmp_path / "gitlab")
    add_remote(repo, "https://gitlab.com/partrita/thing.git")
    assert github_link(repo) is None


def test_github_link_none_without_origin(tmp_path):
    repo = init_repo(tmp_path / "no-remote")
    assert github_link(repo) is None


def test_compare_url_encodes_slashes():
    link = GitHubLink(owner="o", name="r")
    assert link.compare_url("feature/x", "v1") == "https://github.com/o/r/compare/feature%2Fx...v1"
