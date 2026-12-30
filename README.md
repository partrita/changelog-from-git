# changelog-from-git

[![CI](https://github.com/partrita/changelog-from-git/actions/workflows/ci.yml/badge.svg)](https://github.com/partrita/changelog-from-git/actions/workflows/ci.yml)
[![GitHub release](https://img.shields.io/github/release/partrita/changelog-from-git?color=blue)](https://github.com/partrita/changelog-from-git/releases)
[![Python 3.10+](https://img.shields.io/badge/python-3.10%2B-3776AB.svg?logo=python&logoColor=white)](pyproject.toml)
[![dependencies: none](https://img.shields.io/badge/dependencies-none-brightgreen.svg)](pyproject.toml)
[![License: MIT](https://img.shields.io/badge/license-MIT-yellow.svg)](LICENSE)

**Turn Conventional Commits into a Keep a Changelog draft and GitHub release notes — and lint the commit
messages that do not follow the spec — from one zero-dependency Python 3.10+ CLI.**

`changelog-from-git` reads a local git repository with the `git` CLI only (no Python packages, no network):

- **`generate`** — render a Keep a Changelog style `CHANGELOG.md` draft: `### ⚠ BREAKING CHANGES` at the top,
  then `Added` / `Changed` / `Performance` / `Fixed` / `Documentation` / `Tests` / `Build & CI` / `Chores` /
  `Reverted` sections mapped from `feat`, `fix`, `perf`, `refactor`/`style`, `docs`, `test`, `build`/`ci`,
  `chore`, `revert`, plus an `Other Changes` bucket for non-conventional headers and unknown types.
  Items are grouped by scope (`**scope**: description`, scope-less first then alphabetical; `--group-by scope`
  adds `#### scope` subheadings), followed by a `Contributors` list and a
  `**N commits · M contributors · K breaking changes**` summary line.
- **`release-notes`** — GitHub release note style Markdown with emoji section headings, breaking changes
  first, the range/commit summary line and `**Full Changelog**: …/compare/from...to` when the `origin`
  remote is on GitHub (otherwise `**Range**: \`from\`...\`to\``).
- **`lint`** — validate commit headers in a range against Conventional Commits: `L001` invalid format,
  `L002` type not allowed, `L003` header > 100 chars, `L004` description ends with a period,
  `L005` `!` breaking marker without a `BREAKING CHANGE:` footer. Exit `1` when any commit fails.
- **Range discovery** — `--from` defaults to the most recent tag strictly before `--to` (annotated and
  lightweight tags both resolved to their commit); `--to` defaults to `HEAD`; merge commits are skipped.
  `--version` defaults to the tag pointing at `--to` (`v1.2.0` → `1.2.0`), otherwise `Unreleased`.
- **Formats** — `markdown`, `json` (commits, breaking notes, sections, contributors, range SHAs, links) and
  `text`; `--output FILE` saves the result and notes it on stderr.
- **Exit codes** — `0` ok · `1` lint violations · `2` error (not a git repo, unknown revision, bad option…).

## Install

No install needed — run straight from git with [`uvx`](https://docs.astral.sh/uv/):

```bash
uvx --from git+https://github.com/partrita/changelog-from-git \
  changelog-from-git generate --from v1.1.0
```

Or install it:

```bash
pip install git+https://github.com/partrita/changelog-from-git
# PyPI release is planned — until then install from git (or clone + pip install -e .)
```

`git` must be on `PATH`; `changelog-from-git` shells out to the local `git` only.

## Quick start

```bash
# 1. CHANGELOG draft for the range after the previous tag, printed to stdout
changelog-from-git generate --from v1.1.0 --to HEAD --version 1.2.0

# 2. GitHub release notes for the same range, saved to a file
changelog-from-git release-notes --from v1.1.0 --output release-notes.md

# 3. machine-readable JSON (range SHAs, sections, contributors, summaries)
changelog-from-git generate --from v1.1.0 --format json

# 4. CI gate: lint commit messages in the range (exit 1 on violations)
changelog-from-git lint --from v1.1.0
changelog-from-git lint --to v1.1.0 --types feat,fix,deps --format json

# 5. other repos and plain-text output
changelog-from-git generate ../my-repo --from v0.9.0 --format text
changelog-from-git version
```

## Demo (real output)

[`examples/run_demo.sh`](examples/run_demo.sh) builds a throw-away git repository with 16 commits
(`v1.1.0` after 4 commits, then 12 commits with breaking changes, `feat`/`fix`/`perf`/`refactor`/`docs`/
`test`/`chore`, one non-conventional message and one trailing-period message, tagged `v1.2.0` at `HEAD`)
and runs every subcommand on the `v1.1.0..HEAD` range.

`changelog-from-git generate` (auto-detected `--from v1.1.0`, version `1.2.0` from the `v1.2.0` tag) →
[`examples/CHANGELOG.sample.md`](examples/CHANGELOG.sample.md):

````markdown
# Changelog

## [1.2.0] - 2026-12-29

### ⚠ BREAKING CHANGES

- **cli**: rename --out to --output (`fa70767`) — the --out flag was removed; use --output instead.
- **config**: load settings from TOML (`681c5e5`) — config.yaml is no longer read; migrate settings to config.toml.

### Added

- **api**: add json output format (`7f540ec`)
- **parser**: support configurable commit types (`9fa790c`)

### Changed

- **core**: extract commit model (`25b0402`)

### Performance

- **xml**: speed up release note rendering (`8f3e1d4`)

### Fixed

- prevent crash on shallow clones (`21e4816`)
- **cli**: return exit code 2 on missing repo (`cf7a30b`)

### Documentation

- **readme**: document lint exit codes (`2fd35ef`)

### Tests

- add changelog fixtures (`075e904`)

### Chores

- **deps**: bump dev tooling. (`52bb4ac`)

### Other Changes

- Badly formatted commit message (`43f20ac`)

### Contributors

- Taeyoon Kim
- Ada Lovelace

**12 commits · 2 contributors · 2 breaking changes**
````

`changelog-from-git release-notes --from v1.1.0` →
[`examples/release_notes.md`](examples/release_notes.md):

````markdown
## v1.2.0 — 2026-12-29

**12 commits · 2 contributors · 2 breaking changes** · range `v1.1.0`...`HEAD`

### ⚠️ Breaking Changes

- **cli**: rename --out to --output (`fa70767`) — the --out flag was removed; use --output instead.
- **config**: load settings from TOML (`681c5e5`) — config.yaml is no longer read; migrate settings to config.toml.

### ✨ Added

- **api**: add json output format (`7f540ec`)
- **parser**: support configurable commit types (`9fa790c`)

### ♻️ Changed

- **core**: extract commit model (`25b0402`)

### ⚡ Performance

- **xml**: speed up release note rendering (`8f3e1d4`)

### 🐛 Fixed

- prevent crash on shallow clones (`21e4816`)
- **cli**: return exit code 2 on missing repo (`cf7a30b`)

### 📝 Documentation

- **readme**: document lint exit codes (`2fd35ef`)

### ✅ Tests

- add changelog fixtures (`075e904`)

### 🧹 Chores

- **deps**: bump dev tooling. (`52bb4ac`)

### 📦 Other Changes

- Badly formatted commit message (`43f20ac`)

**Range**: `v1.1.0`...`HEAD`
````

`changelog-from-git lint --from v1.1.0` (exit `1`) → [`examples/lint.txt`](examples/lint.txt):

```text
changelog-from-git lint — v1.1.0..HEAD (12 commits)

fa70767  PASS  feat(cli)!: rename --out to --output
9fa790c  PASS  feat(parser): support configurable commit types
21e4816  PASS  fix: prevent crash on shallow clones
8f3e1d4  PASS  perf(xml): speed up release note rendering
25b0402  PASS  refactor(core): extract commit model
2fd35ef  PASS  docs(readme): document lint exit codes
075e904  PASS  test: add changelog fixtures
52bb4ac  FAIL  L004  description ends with a period — chore(deps): bump dev tooling.
681c5e5  PASS  feat(config): load settings from TOML
43f20ac  FAIL  L001  header does not match `type(scope)!: description` — Badly formatted commit message
7f540ec  PASS  feat(api): add json output format
cf7a30b  PASS  fix(cli): return exit code 2 on missing repo

Summary
  commits checked : 12
  passed          : 10
  failed          : 2
  violations      : 2 (L001 1, L004 1)
Result: FAIL — 2 commit(s) with 2 violation(s)
```

`changelog-from-git generate --from v1.1.0 --format json` → [`examples/report.json`](examples/report.json)
(excerpt):

```json
{
  "tool": "changelog-from-git",
  "version": "0.1.0",
  "document": "changelog",
  "repo": ".",
  "range": {
    "from": "v1.1.0",
    "from_sha": "78d3eec988d8b0ddb0e0fc51242a8c6e2c1a9423",
    "to": "HEAD",
    "to_sha": "cf7a30b0d3d9e6235149f4deb0279d16dcdca00d"
  },
  "release": {
    "version": "1.2.0",
    "tag": "v1.2.0",
    "title": "1.2.0",
    "date": "2026-12-29"
  },
  "summary": {
    "commits": 12,
    "conventional": 11,
    "non_conventional": 1,
    "breaking": 2,
    "contributors": 2,
    "by_type": {
      "chore": 1,
      "docs": 1,
      "feat": 4,
      "fix": 2,
      "perf": 1,
      "refactor": 1,
      "test": 1
    }
  },
  "breaking": [
    {
      "hash": "fa707675648a03ce709b34599e4e864ab89724f8",
      "short_hash": "fa70767",
      "type": "feat",
      "scope": "cli",
      "breaking": true,
      "breaking_note": "the --out flag was removed; use --output instead.",
      "description": "rename --out to --output",
      "subject": "feat(cli)!: rename --out to --output",
      "author": {
        "name": "Taeyoon Kim",
        "email": "partrita@users.noreply.github.com"
      },
      "date": "2026-11-24"
    }
  ]
}
```

Every output above is regenerated byte-for-byte by [`examples/run_demo.sh`](examples/run_demo.sh); the
outputs are deterministic because the demo sets fixed author/committer dates and identities.

## Conventional Commits mapping

Header format: `type(scope)!: description` (scope and `!` optional, one space after `:`).

| Type | Section | Type | Section |
| --- | --- | --- | --- |
| `feat` | Added | `test` | Tests |
| `fix` | Fixed | `build`, `ci` | Build & CI |
| `perf` | Performance | `chore` | Chores |
| `refactor`, `style` | Changed | `revert` | Reverted |
| `docs` | Documentation | anything else / non-conventional | Other Changes |

- **Breaking changes** are commits with `!` before the colon (`feat(cli)!: …`) **or** a
  `BREAKING CHANGE:` / `BREAKING-CHANGE:` footer in the body (footer text becomes the note shown after
  `—`). They are listed once at the top under `### ⚠ BREAKING CHANGES` / `### ⚠️ Breaking Changes` and are
  not repeated in their type section.
- **Scope grouping**: entries in a section are ordered by scope (no scope first, then alphabetical scope)
  and rendered as `- **scope**: description (\`hash\`)`, or without the bold prefix when there is no scope.
  `--group-by scope` renders `#### scope` subheadings inside each section (scope-less commits go under
  `#### general`).
- **Unknown types** (e.g. `wip: …`) and **non-conventional headers** go to `Other Changes` in chronological
  order; they stay in the commit count and are reported by `lint`.
- **Commit links**: when `origin` is a github.com remote, short hashes link to
  `https://github.com/<owner>/<repo>/commit/<sha>` and the changelog/release notes get a compare link
  (`…/compare/<from>...<to>`). Without a GitHub remote, plain `` `hash` `` codes are used.

## CLI reference

```
changelog-from-git generate     [REPO_PATH] [--from TAG] [--to REF] [--version VER]
                                [--format markdown|json|text] [--group-by type|scope] [--output FILE]
changelog-from-git release-notes [REPO_PATH] [--from TAG] [--to REF] [--version VER]
                                [--format markdown|json|text] [--group-by type|scope] [--output FILE]
changelog-from-git lint         [REPO_PATH] [--from TAG] [--to REF] [--types LIST]
                                [--format text|json] [--output FILE]
changelog-from-git version
changelog-from-git --version
```

| Option | Meaning |
| --- | --- |
| `REPO_PATH` | git repository path (default: `.`); may be a subdirectory of a work tree |
| `--from TAG` | start revision, exclusive (default: most recent tag strictly before `--to`) |
| `--to REF` | end revision (default: `HEAD`) |
| `--version VER` | version label for the heading (default: tag at `--to` → `1.2.0`, else `Unreleased`) |
| `--format` | `markdown` (default), `json`, `text` (`lint`: `text` default, `json`) |
| `--group-by` | `type` (default) or `scope` (adds `#### scope` subheadings) |
| `--types LIST` | `lint` only: comma-separated allowed types (default: `feat,fix,perf,refactor,docs,test,chore,build,ci,style,revert`) |
| `--output FILE` | write to `FILE` (note on stderr) instead of stdout |

### How the range is chosen

1. `--to` is resolved to a commit SHA (`HEAD` by default).
2. If `--from` is given it is resolved to a SHA; the range is `from..to`.
3. Otherwise the tags whose commits are reachable from `--to` are listed newest-first
   (`git tag --merged <to> --sort=-creatordate`), tags pointing **at** `--to` are skipped, and the first
   remaining tag becomes `--from`. With no earlier tag the whole history up to `--to` is included.
4. Commits are read with `git log --no-merges from..to` (oldest first). Merge commits are ignored.

### Lint codes

| Code | Meaning |
| --- | --- |
| `L001` | header does not match `type(scope)!: description` (non-conventional commit) |
| `L002` | type is not in the allowed set (`--types`) |
| `L003` | header is longer than 100 characters |
| `L004` | description ends with a period |
| `L005` | breaking change marked with `!` has no `BREAKING CHANGE:` footer |

### JSON output

`generate`/`release-notes --format json` and `lint --format json` share the envelope
`tool`, `version`, `document` (`changelog` / `release-notes` / `lint`), `range` (`from`, `from_sha`, `to`,
`to_sha`), plus:

- documents: `repo`, `release` (`version`, `tag`, `title`, `date`), `summary` (`commits`,
  `conventional`, `non_conventional`, `breaking`, `contributors`, `by_type`), `breaking[]`,
  `sections[]` (`heading`, `types`, `commits[]`), `other[]`, `contributors[]` (`name`, `email`,
  `commits`), `links` (`repository`, `compare`);
- lint: `passed`, `summary` (`checked`, `passed`, `failed`, `violations`, `by_code`), `commits[]`
  (`hash`, `short_hash`, `subject`, `conventional`, `passed`, `issues[]` with `code` and `message`).

### Exit codes

| Code | Meaning |
| --- | --- |
| `0` | ok — changelog/release notes rendered, or lint found no violations |
| `1` | `lint` found at least one violation |
| `2` | error — not a git repository, path missing, unknown `--from`/`--to` revision, unwritable `--output`, invalid option |

## Use in CI / release flow

```yaml
# publish a release note from the tag range and fail on bad commit messages
- run: changelog-from-git lint --from "$(git describe --tags --abbrev=0 HEAD^)" --to HEAD
- run: changelog-from-git release-notes --to HEAD --output release-notes.md
- run: gh release create "$(git describe --tags --abbrev=0)" --notes-file release-notes.md
```

## CI

A ready-to-use GitHub Actions workflow lives at [`ci/ci.yml`](ci/ci.yml) (Python 3.10–3.13, `ruff`, `pytest`,
demo diff, build). GitHub Apps without `workflows` permission cannot push `.github/workflows/`, so copy it from
the GitHub web UI (or a token with `workflow` scope):

```bash
mkdir -p .github/workflows && cp ci/ci.yml .github/workflows/ci.yml
```

## Development

```bash
uv venv && uv pip install -e ".[dev]"
pytest                      # test suite
ruff check .                # lint
bash examples/run_demo.sh   # regenerate the committed example outputs
uv build                    # wheel + sdist
```

## Limitations

- Requires the `git` executable; it reads the repository through `git` subprocesses (no libgit2, no network).
- Commit dates and SHAs come from git — regenerate the demo outputs after changing commit dates/content.
- Shallow clones limit how far back tags and commits can be discovered; fetch tags (`git fetch --tags --unshallow`)
  when generating for older ranges.
- Breaking changes are listed only under BREAKING CHANGES (not repeated in their type section), and merge
  commits are skipped by design.

## License

MIT — see [LICENSE](LICENSE).
