# changelog-from-git

[![CI](https://github.com/partrita/changelog-from-git/actions/workflows/ci.yml/badge.svg)](https://github.com/partrita/changelog-from-git/actions/workflows/ci.yml)
[![GitHub release](https://img.shields.io/github/release/partrita/changelog-from-git?color=blue)](https://github.com/partrita/changelog-from-git/releases)
[![Rust 1.80+](https://img.shields.io/badge/rust-1.80%2B-orange.svg?logo=rust&logoColor=white)](Cargo.toml)
[![pure Rust](https://img.shields.io/badge/pure%20Rust-single%20binary-brightgreen.svg)](Cargo.toml)
[![License: MIT](https://img.shields.io/badge/license-MIT-yellow.svg)](LICENSE)

**Turn Conventional Commits into a Keep a Changelog draft and GitHub release notes — and lint the commit
messages that do not follow the spec — from one pure Rust static binary (zero runtime dependencies).**

`changelog-from-git` **v0.2.0 — a pure Rust rewrite (single static binary)** produces the same documents,
lint reports and exit codes as v0.1.0 with byte-identical output.

<sub>v0.2.0 is a pure Rust rewrite of the v0.1.0 Python CLI (the zero-dependency Python 3.10+ baseline is
preserved at git tag `v0.1.0`). The only crate dependency is `regex` — no Python runtime, no libc, no C
compiler needed; the release asset is a statically linked x86_64 Linux musl binary.</sub>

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

**Prebuilt static binary (Linux x86_64, musl — no libc, no Python):** download the
`changelog-from-git-x86_64-unknown-linux-musl` asset from the
[v0.2.0 release](https://github.com/partrita/changelog-from-git/releases/tag/v0.2.0), `chmod +x` it and run it:

```bash
curl -LO https://github.com/partrita/changelog-from-git/releases/download/v0.2.0/changelog-from-git-x86_64-unknown-linux-musl
chmod +x changelog-from-git-x86_64-unknown-linux-musl
mv changelog-from-git-x86_64-unknown-linux-musl ~/.local/bin/changelog-from-git
changelog-from-git version
```

**From source** (Rust 1.80+):

```bash
git clone https://github.com/partrita/changelog-from-git && cd changelog-from-git
cargo build --release            # target/release/changelog-from-git
# or a static musl build:
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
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

- **cli**: rename --out to --output (`678dac2`) — the --out flag was removed; use --output instead.
- **config**: load settings from TOML (`c4f3fc0`) — config.yaml is no longer read; migrate settings to config.toml.

### Added

- **api**: add json output format (`d8f8232`)
- **parser**: support configurable commit types (`a089dcf`)

### Changed

- **core**: extract commit model (`26a8ec3`)

### Performance

- **xml**: speed up release note rendering (`6bab219`)

### Fixed

- prevent crash on shallow clones (`1c4049b`)
- **cli**: return exit code 2 on missing repo (`32632ac`)

### Documentation

- **readme**: document lint exit codes (`3115838`)

### Tests

- add changelog fixtures (`3f6f332`)

### Chores

- **deps**: bump dev tooling. (`0592d74`)

### Other Changes

- Badly formatted commit message (`e39f373`)

### Contributors

- Kim Taeyun
- Ada Lovelace

**12 commits · 2 contributors · 2 breaking changes**
````

`changelog-from-git release-notes --from v1.1.0` →
[`examples/release_notes.md`](examples/release_notes.md):

````markdown
## v1.2.0 — 2026-12-29

**12 commits · 2 contributors · 2 breaking changes** · range `v1.1.0`...`HEAD`

### ⚠️ Breaking Changes

- **cli**: rename --out to --output (`678dac2`) — the --out flag was removed; use --output instead.
- **config**: load settings from TOML (`c4f3fc0`) — config.yaml is no longer read; migrate settings to config.toml.

### ✨ Added

- **api**: add json output format (`d8f8232`)
- **parser**: support configurable commit types (`a089dcf`)

### ♻️ Changed

- **core**: extract commit model (`26a8ec3`)

### ⚡ Performance

- **xml**: speed up release note rendering (`6bab219`)

### 🐛 Fixed

- prevent crash on shallow clones (`1c4049b`)
- **cli**: return exit code 2 on missing repo (`32632ac`)

### 📝 Documentation

- **readme**: document lint exit codes (`3115838`)

### ✅ Tests

- add changelog fixtures (`3f6f332`)

### 🧹 Chores

- **deps**: bump dev tooling. (`0592d74`)

### 📦 Other Changes

- Badly formatted commit message (`e39f373`)

**Range**: `v1.1.0`...`HEAD`
````

`changelog-from-git lint --from v1.1.0` (exit `1`) → [`examples/lint.txt`](examples/lint.txt):

```text
changelog-from-git lint — v1.1.0..HEAD (12 commits)

678dac2  PASS  feat(cli)!: rename --out to --output
a089dcf  PASS  feat(parser): support configurable commit types
1c4049b  PASS  fix: prevent crash on shallow clones
6bab219  PASS  perf(xml): speed up release note rendering
26a8ec3  PASS  refactor(core): extract commit model
3115838  PASS  docs(readme): document lint exit codes
3f6f332  PASS  test: add changelog fixtures
0592d74  FAIL  L004  description ends with a period — chore(deps): bump dev tooling.
c4f3fc0  PASS  feat(config): load settings from TOML
e39f373  FAIL  L001  header does not match `type(scope)!: description` — Badly formatted commit message
d8f8232  PASS  feat(api): add json output format
32632ac  PASS  fix(cli): return exit code 2 on missing repo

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
  "version": "0.2.0",
  "document": "changelog",
  "repo": ".",
  "range": {
    "from": "v1.1.0",
    "from_sha": "78d3eec988d8b0ddb0e0fc51242a8c6e2c1a9423",
    "to": "HEAD",
    "to_sha": "32632ac0d3d9e6235149f4deb0279d16dcdca00d"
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
      "hash": "678dac25648a03ce709b34599e4e864ab89724f8",
      "short_hash": "678dac2",
      "type": "feat",
      "scope": "cli",
      "breaking": true,
      "breaking_note": "the --out flag was removed; use --output instead.",
      "description": "rename --out to --output",
      "subject": "feat(cli)!: rename --out to --output",
      "author": {
        "name": "Kim Taeyun",
        "email": "partrita@users.noreply.github.com"
      },
      "date": "2026-11-24"
    }
  ]
}
```

Every output above is regenerated byte-for-byte by [`examples/run_demo.sh`](examples/run_demo.sh); the
outputs are deterministic because the demo sets fixed author/committer dates and identities.

## Performance (real benchmarks)

Python v0.1.0 baseline vs Rust v0.2.0 release binary (warm median of 3 runs, byte-identical output; version string normalised).
Dataset: synthetic repository of 3,000 Conventional-commit-style commits built with `git fast-import`
(tags `v1.0.0`@1000, `v2.0.0`@2000, `v3.0.0`@3000, GitHub `origin` remote, 3 authors, breaking footers).
Reproduce with `bench_batch8_cfg.py` in the migration workspace.

| Tool | Workload | Python v0.1.0 | Rust v0.2.0 | Speed-up |
|---|---|---:|---:|---:|
| changelog-from-git | `generate v2.0.0..v3.0.0 --format markdown` (1,000 commits) | 0.054 s | 0.019 s | **2.86×** |
| changelog-from-git | `generate v1.0.0..v3.0.0 --format markdown` (2,000 commits, 299 KB out) | 0.066 s | 0.036 s | **1.86×** |
| changelog-from-git | `generate v1.0.0..v3.0.0 --format json` (1.0 MB out) | 0.085 s | 0.039 s | **2.17×** |
| changelog-from-git | `generate v1.0.0..v3.0.0 --format text` | 0.067 s | 0.034 s | **1.94×** |
| changelog-from-git | `generate v1.0.0..v3.0.0 --group-by scope` | 0.070 s | 0.034 s | **2.07×** |
| changelog-from-git | `generate v1.0.0..v3.0.0 --format json --output out.json` | 0.080 s | 0.037 s | **2.18×** |
| changelog-from-git | `release-notes v1.0.0..v3.0.0 --format markdown` | 0.070 s | 0.034 s | **2.09×** |
| changelog-from-git | `release-notes v1.0.0..v3.0.0 --format json` | 0.090 s | 0.038 s | **2.38×** |
| changelog-from-git | `lint v1.0.0..v3.0.0 --format text` (2,000 commits, exit 1) | 0.064 s | 0.019 s | **3.39×** |
| changelog-from-git | `lint v1.0.0..v3.0.0 --format json` | 0.071 s | 0.022 s | **3.27×** |
| changelog-from-git | `lint v1.0.0..v3.0.0 --types feat,fix` | 0.069 s | 0.021 s | **3.31×** |
| changelog-from-git | `generate` auto range `v2.0.0..HEAD` (1,000 commits) | 0.066 s | 0.026 s | **2.56×** |
| changelog-from-git | `generate --to v3.0.0 --version 3.1.0` | 0.064 s | 0.026 s | **2.48×** |
| changelog-from-git | `version` (process startup) | 0.0358 s | 0.0005 s | **71.7×** |

Wall time is dominated by the `git log` subprocess (`git` is invoked once per run); the parsing,
grouping and rendering work itself is 2–3.4× faster.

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

A ready-to-use GitHub Actions workflow lives at [`ci/ci.yml`](ci/ci.yml) (Rust: `cargo fmt --check`,
`cargo clippy --all-targets -D warnings`, `cargo test --locked`, release build, demo diff, scratch-repo
CLI exit-code smoke test, static `x86_64-unknown-linux-musl` build + artifact). GitHub Apps without
`workflows` permission cannot push `.github/workflows/`, so copy it from the GitHub web UI (or a token with
`workflow` scope):

```bash
mkdir -p .github/workflows && cp ci/ci.yml .github/workflows/ci.yml
```

## Development

```bash
cargo fmt --check
cargo clippy --target x86_64-unknown-linux-musl --all-targets -- -D warnings
cargo test --locked --target x86_64-unknown-linux-musl     # 97 tests
cargo build --release --target x86_64-unknown-linux-musl
bash examples/run_demo.sh                                  # regenerate the committed example outputs
```

Layout:

```text
src/
  main.rs      binary entry point
  lib.rs       library surface
  cli.rs       argparse-compatible CLI (generate, release-notes, lint, version), exit codes
  helptext.rs  verbatim argparse help / usage texts
  commits.rs   Conventional Commit parsing + changelog model (sections, breaking, contributors)
  gitio.rs     git subprocess wrapper: refs, tags, log parsing, GitHub remote links
  lint.rs      lint rules L001–L005 and text/JSON lint reports
  render.rs    CHANGELOG / release-notes / text / JSON renderers
  json.rs      Python-compatible JSON serializer (ensure_ascii=False, indent=2)
  pytext.rs    Python-compatible splitlines/strip/clip/repr and URL quote helpers
  errors.rs    ChangelogError
examples/      run_demo.sh + committed CHANGELOG.sample.md, release_notes.md, report.json, lint.txt
tests/         cli.rs (38 end-to-end CLI tests), examples.rs (demo regeneration)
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
