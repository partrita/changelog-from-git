# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project adheres to [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-30

### Added

- `changelog-from-git generate [REPO_PATH] [--from TAG] [--to REF] [--version VER] [--format markdown|json|text] [--group-by type|scope] [--output FILE]`
  — renders a Keep a Changelog style `CHANGELOG.md` draft (`# Changelog`, `## [version] - date` or
  `## [Unreleased]`, `### ⚠ BREAKING CHANGES` at the top, type sections, `Other Changes`, `Contributors`, and a
  `**N commits · M contributors · K breaking changes**` summary line).
- `changelog-from-git release-notes [REPO_PATH] [--from TAG] [--to REF] [--version VER] [--format ...] [--group-by ...] [--output FILE]`
  — GitHub release note style Markdown with emoji section headings, breaking changes first, a range/summary
  line, and `**Full Changelog**: https://github.com/<owner>/<repo>/compare/<from>...<to>` when `origin` is a
  GitHub remote (otherwise `**Range**: \`from\`...\`to\``).
- `changelog-from-git lint [REPO_PATH] [--from TAG] [--to REF] [--types LIST] [--format text|json] [--output FILE]`
  — validates commit headers in the range: `L001` invalid format, `L002` type not in the allowed set, `L003`
  header longer than 100 characters, `L004` description ends with a period, `L005` `!` breaking marker without a
  `BREAKING CHANGE:` footer. Exit `1` when any commit fails.
- `changelog-from-git version`, `--version`, `python -m changelog_from_git`.
- Conventional Commit parsing: `type(scope)!: description` header, `BREAKING CHANGE:` / `BREAKING-CHANGE:`
  multi-line footers (stopping at the next footer or blank line), scope grouping (`**scope**: description`,
  scope-less first then alphabetical; `--group-by scope` adds `#### scope` subheadings), unknown types and
  non-conventional headers collected in `Other Changes` in chronological order, breaking commits listed only
  under BREAKING CHANGES.
- Type → section mapping: `feat`→Added, `fix`→Fixed, `perf`→Performance, `refactor`/`style`→Changed,
  `docs`→Documentation, `test`→Tests, `build`/`ci`→Build & CI, `chore`→Chores, `revert`→Reverted.
- Range discovery through the git CLI: `--to` defaults to `HEAD`; `--from` defaults to the most recent tag
  strictly before `--to` (annotated and lightweight tags resolved to their commit, `git tag --merged --sort=-creatordate`);
  no earlier tag means the whole history; merge commits skipped (`git log --no-merges`), commits ordered oldest first.
- Version discovery: `--version` wins, else the tag pointing at `--to` (`v1.2.0` → `1.2.0`), else `Unreleased`;
  date is the committer date of `--to` (`YYYY-MM-DD`).
- JSON document (`tool`, `version`, `document`, `repo`, `range` with `from_sha`/`to_sha`, `release`, `summary`
  with `by_type`, `breaking[]` with `breaking_note`, `sections[]`, `other[]`, `contributors[]`, `links`) and
  plain-text outline format.
- GitHub remote parsing (`https://`, `git@github.com:`, `ssh://git@github.com/`) for commit links and compare URLs.
- Exit codes: `0` ok, `1` lint violations, `2` error (repository path missing, not a git repository, unknown
  revision, unwritable `--output`, invalid option).
- Demo assets under `examples/`: `run_demo.sh` builds a 16-commit throw-away repository (12 commits in
  `v1.1.0..HEAD`: breaking `!` + footer, footer-only breaking, feat, fix, perf, refactor, docs, test, chore,
  non-conventional message, trailing-period message, `v1.2.0` tag at `HEAD`) and commits deterministic outputs
  `CHANGELOG.sample.md`, `release_notes.md`, `report.json`, `lint.txt`.
- Test suite (`pytest`, 133 tests) covering header/footer parsing, section/scope grouping, contributors,
  range and tag discovery, merge exclusion, GitHub remote links, all lint codes, every renderer, CLI exit
  codes and error paths, and byte-for-byte reproduction of the committed demo outputs.
- CI workflow template in `ci/ci.yml` (Python 3.10–3.13, ruff, pytest, demo diff, scratch-repo CLI smoke test, build).

[0.1.0]: https://github.com/partrita/changelog-from-git/releases/tag/v0.1.0
