"""Command line interface for changelog-from-git."""

from __future__ import annotations

import argparse
import sys
from collections.abc import Sequence
from pathlib import Path

from . import __version__
from .commits import Changelog, build_changelog, display_version, normalise_tag_version, parse_commit
from .errors import ChangelogError
from .gitio import commit_date, ensure_repo, github_link, list_commits, previous_tag, resolve_ref, tags_at
from .lint import lint_commits, parse_allowed_types, render_lint
from .render import render_document

PROG = "changelog-from-git"


def _emit(text: str, output: str | None) -> None:
    if output:
        path = Path(output)
        try:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        except OSError as exc:
            raise ChangelogError(f"cannot write {output}: {exc.strerror or exc}") from exc
        print(f"{PROG}: wrote {output}", file=sys.stderr)
    else:
        sys.stdout.write(text)


def _resolve_range(repo_arg: str, from_ref: str | None, to_ref: str) -> tuple[Path, str, str | None, str | None]:
    """Validate the repo and return (repo, to_sha, effective_from_ref, from_sha)."""

    repo = Path(repo_arg)
    ensure_repo(repo)
    to_sha = resolve_ref(repo, to_ref)
    if from_ref:
        return repo, to_sha, from_ref, resolve_ref(repo, from_ref)
    previous = previous_tag(repo, to_sha)
    if previous is None:
        return repo, to_sha, None, None
    return repo, to_sha, previous.name, previous.commit


def _resolve_version(
    requested: str | None, repo: Path, to_sha: str, to_ref: str
) -> tuple[str | None, str | None]:
    """Return (display_version, tag) from --version or the tag pointing at --to."""

    tags = tags_at(repo, to_sha)
    tag: str | None = None
    if to_ref in tags:
        tag = to_ref
    elif tags:
        tag = tags[0]
    if requested:
        return display_version(requested), tag
    if tag:
        return normalise_tag_version(tag), tag
    return None, None


def _build_changelog(
    repo_arg: str,
    from_ref: str | None,
    to_ref: str,
    requested_version: str | None,
    document: str,
) -> Changelog:
    repo, to_sha, effective_from_ref, from_sha = _resolve_range(repo_arg, from_ref, to_ref)
    commits = [parse_commit(raw) for raw in list_commits(repo, from_sha, to_sha)]
    version, tag = _resolve_version(requested_version, repo, to_sha, to_ref)
    link = github_link(repo)
    compare_url = link.compare_url(effective_from_ref, to_ref) if link and effective_from_ref else None
    repository_url = link.repository_url if link else None
    commit_template = f"{link.repository_url}/commit/{{sha}}" if link else None
    return build_changelog(
        commits,
        document=document,
        repo=repo_arg,
        from_ref=effective_from_ref,
        from_sha=from_sha,
        to_ref=to_ref,
        to_sha=to_sha,
        version=version,
        tag=tag,
        date=commit_date(repo, to_sha),
        compare_url=compare_url,
        repository_url=repository_url,
        commit_url_template=commit_template,
    )


def _cmd_generate(args: argparse.Namespace) -> int:
    changelog = _build_changelog(args.repo_path, args.from_ref, args.to, args.version, "changelog")
    _emit(render_document(changelog, args.format, group_by=args.group_by), args.output)
    return 0


def _cmd_release_notes(args: argparse.Namespace) -> int:
    changelog = _build_changelog(args.repo_path, args.from_ref, args.to, args.version, "release-notes")
    _emit(render_document(changelog, args.format, group_by=args.group_by), args.output)
    return 0


def _cmd_lint(args: argparse.Namespace) -> int:
    repo, to_sha, from_label, from_sha = _resolve_range(args.repo_path, args.from_ref, args.to)
    commits = [parse_commit(raw) for raw in list_commits(repo, from_sha, to_sha)]
    result = lint_commits(
        commits,
        parse_allowed_types(args.types),
        range_from=from_label,
        range_to=args.to,
    )
    _emit(render_lint(result, args.format), args.output)
    return 0 if result.ok() else 1


def _cmd_version(_args: argparse.Namespace) -> int:
    print(f"{PROG} {__version__}")
    return 0


def _add_range_options(parser: argparse.ArgumentParser) -> None:
    parser.add_argument(
        "repo_path",
        nargs="?",
        default=".",
        metavar="REPO_PATH",
        help="path to the git repository (default: .)",
    )
    parser.add_argument(
        "--from",
        dest="from_ref",
        metavar="TAG",
        help="start revision/tag, exclusive (default: most recent tag before --to)",
    )
    parser.add_argument("--to", default="HEAD", metavar="REF", help="end revision/tag (default: HEAD)")


def _add_document_options(parser: argparse.ArgumentParser) -> None:
    parser.add_argument(
        "--version",
        dest="version",
        metavar="VER",
        help="version label for the heading (default: tag at --to, else Unreleased)",
    )
    parser.add_argument(
        "--format",
        choices=("markdown", "json", "text"),
        default="markdown",
        help="output format (default: markdown)",
    )
    parser.add_argument(
        "--group-by",
        choices=("type", "scope"),
        default="type",
        help="type = one section per type; scope = also add per-scope subheadings (default: type)",
    )
    parser.add_argument("--output", metavar="FILE", help="write the output to FILE instead of stdout")


def _build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog=PROG,
        description="Generate CHANGELOG.md drafts and GitHub release notes from Conventional Commits, "
        "and lint commit messages.",
    )
    parser.add_argument("--version", action="version", version=f"{PROG} {__version__}")
    sub = parser.add_subparsers(dest="subcommand", required=True)

    generate = sub.add_parser("generate", help="render a Keep a Changelog style CHANGELOG draft")
    _add_range_options(generate)
    _add_document_options(generate)
    generate.set_defaults(func=_cmd_generate)

    notes = sub.add_parser("release-notes", help="render GitHub release notes for a version range")
    _add_range_options(notes)
    _add_document_options(notes)
    notes.set_defaults(func=_cmd_release_notes)

    lint = sub.add_parser("lint", help="validate commit messages against Conventional Commits")
    _add_range_options(lint)
    lint.add_argument(
        "--format",
        choices=("text", "json"),
        default="text",
        help="output format (default: text)",
    )
    lint.add_argument(
        "--types",
        metavar="LIST",
        help="comma-separated allowed types (default: feat,fix,perf,refactor,docs,test,chore,build,ci,style,revert)",
    )
    lint.add_argument("--output", metavar="FILE", help="write the report to FILE instead of stdout")
    lint.set_defaults(func=_cmd_lint)

    version = sub.add_parser("version", help="print the version")
    version.set_defaults(func=_cmd_version)

    return parser


def main(argv: Sequence[str] | None = None) -> int:
    parser = _build_parser()
    args = parser.parse_args(argv)
    try:
        return int(args.func(args))
    except ChangelogError as exc:
        print(f"{PROG}: error: {exc}", file=sys.stderr)
        return 2
