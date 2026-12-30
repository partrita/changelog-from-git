# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project adheres to [Semantic Versioning](https://semver.org/).

## [0.2.0] - 2026-12-30

### Changed

- **Rewritten in pure Rust** — the CLI is now a single statically linked binary (x86_64 Linux musl,
  1,999,672 B / 2.00 MB, stripped, static-pie) with only one pure-Rust dependency (`regex =1.13.2`,
  no C compiler, no Python runtime, no libc needed). The v0.1.0 Python implementation (zero dependencies)
  remains in git history at tag `v0.1.0`.
- CLI parity preserved 1:1: `generate`, `release-notes`, `lint`, `version`, `--version`, `--help`,
  help/usage/error messages, exit codes (`0`/`1`/`2`), Conventional Commit parsing (`type(scope)!: description`,
  multi-line `BREAKING CHANGE:` / `BREAKING-CHANGE:` footers), section/scope grouping, contributor dedupe,
  range/tag discovery (`git tag --merged --sort=-creatordate`, lightweight + annotated tags, merge exclusion),
  GitHub remote parsing (`https://`, `git@github.com:`, `ssh://git@github.com/`) with `urllib.parse.quote`
  compare URLs, Markdown/JSON/text renderers and lint codes `L001`–`L005` — verified by a 196-case
  Python-vs-Rust parity harness (196/196 byte-identical stdout, stderr, exit codes and generated files,
  incl. rich footer/unicode/scope fixtures, multiple tags, empty repos and `--output` error paths).
  Deliberate difference: long options must be spelled out in full (argparse's unambiguous prefix
  abbreviation is not supported).
- Obsolete Python packaging (`pyproject.toml`, `src/changelog_from_git/`, pytest suite, wheel/sdist) removed;
  crate layout is `Cargo.toml`, `src/lib.rs` + `src/main.rs`, `tests/cli.rs`, `tests/examples.rs`.
- `examples/run_demo.sh` runs the Rust binary (`CHANGELOG_FROM_GIT_BIN` env or
  `target/x86_64-unknown-linux-musl/release/changelog-from-git`); all committed `examples/` outputs were
  regenerated for `0.2.0` (only the embedded version string in `report.json` changed).
- `ci/ci.yml` rewritten for Rust CI: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`,
  `cargo test --locked`, release build, demo dogfood diff, scratch-repo CLI exit-code smoke test, and a
  static `x86_64-unknown-linux-musl` build job that uploads the binary as an artifact.

### Added

- **Benchmarks (Python v0.1.0 → Rust v0.2.0, warm median of 3 runs, byte-identical output; version string
  normalised):** synthetic repository of 3,000 Conventional-commit-style commits built with
  `git fast-import` (tags `v1.0.0`@1000, `v2.0.0`@2000, `v3.0.0`@3000, GitHub `origin` remote, 3 authors,
  breaking footers).
  - `generate v2.0.0..v3.0.0 --format markdown` (1,000 commits): **0.0543 s → 0.0190 s (2.86×)**
  - `generate v1.0.0..v3.0.0 --format markdown` (2,000 commits, 299 KB out): **0.0661 s → 0.0356 s (1.86×)**
  - `generate v1.0.0..v3.0.0 --format json` (1.0 MB out): **0.0845 s → 0.0390 s (2.17×)**
  - `generate v1.0.0..v3.0.0 --format text`: **0.0669 s → 0.0344 s (1.94×)**
  - `generate v1.0.0..v3.0.0 --group-by scope`: **0.0701 s → 0.0339 s (2.07×)**
  - `generate v1.0.0..v3.0.0 --format json --output out.json`: **0.0800 s → 0.0367 s (2.18×)**
  - `release-notes v1.0.0..v3.0.0 --format markdown`: **0.0703 s → 0.0336 s (2.09×)**
  - `release-notes v1.0.0..v3.0.0 --format json`: **0.0896 s → 0.0377 s (2.38×)**
  - `lint v1.0.0..v3.0.0 --format text` (2,000 commits, exit 1): **0.0638 s → 0.0188 s (3.39×)**
  - `lint v1.0.0..v3.0.0 --format json`: **0.0714 s → 0.0219 s (3.27×)**
  - `lint v1.0.0..v3.0.0 --types feat,fix`: **0.0691 s → 0.0209 s (3.31×)**
  - `generate` auto range `v2.0.0..HEAD` (1,000 commits): **0.0661 s → 0.0258 s (2.56×)**
  - `generate --to v3.0.0 --version 3.1.0`: **0.0643 s → 0.0259 s (2.48×)**
  - `version` (process startup): **0.0358 s → 0.0005 s (71.7×)**
  (Wall time is dominated by the `git log` subprocess; tool-owned work is 2–3.4× faster.)
- 97 Rust tests (57 unit: Conventional Commit header/footer parsing, section/scope grouping, contributors,
  summary, lint rules and renderers, Markdown/JSON/text renderers, JSON writer, GitHub link regex + quote;
  38 CLI end-to-end ported from the pytest suite incl. merges, lightweight/multiple tags, remote variants,
  unicode; 2 bundled `examples/` tests incl. demo regeneration) replacing the v0.1.0 pytest suite (133 tests).
- Prebuilt static binary asset attached to the GitHub Release:
  `changelog-from-git-x86_64-unknown-linux-musl`.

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
