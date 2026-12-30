#!/usr/bin/env bash
# Build a throw-away git repository with sample Conventional Commits, run changelog-from-git on it
# and regenerate the committed example outputs (CHANGELOG.sample.md, release_notes.md, report.json, lint.txt).
# Used by CI to dogfood the CLI: after running, `git diff --exit-code -- examples/` must be clean.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${CHANGELOG_DEMO_OUT:-$ROOT/examples}"

if [ -n "${CHANGELOG_FROM_GIT_BIN:-}" ]; then
  BIN="$CHANGELOG_FROM_GIT_BIN"
elif [ -x "$ROOT/target/x86_64-unknown-linux-musl/release/changelog-from-git" ]; then
  BIN="$ROOT/target/x86_64-unknown-linux-musl/release/changelog-from-git"
elif [ -x "$ROOT/target/release/changelog-from-git" ]; then
  BIN="$ROOT/target/release/changelog-from-git"
else
  BIN="changelog-from-git"
fi

# Make a relative binary path absolute: the script later cds into the temporary demo repository.
case "$BIN" in
  */*) BIN="$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN")" ;;
esac

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
DEMO="$WORK/demo-repo"
mkdir -p "$DEMO"
git -C "$DEMO" init -q -b main
git -C "$DEMO" config commit.gpgsign false
git -C "$DEMO" config tag.gpgsign false

KIM="Taeyoon Kim"
KIM_EMAIL="partrita@users.noreply.github.com"
ADA="Ada Lovelace"
ADA_EMAIL="ada@example.com"

commit() {
  # commit <iso-date> <author-name> <author-email> <message>
  local date="$1" name="$2" email="$3" message="$4"
  printf 'entry %s\n' "$date" >> "$DEMO/notes.txt"
  git -C "$DEMO" add notes.txt
  GIT_AUTHOR_DATE="$date" GIT_COMMITTER_DATE="$date" \
  GIT_AUTHOR_NAME="$name" GIT_AUTHOR_EMAIL="$email" \
  GIT_COMMITTER_NAME="$name" GIT_COMMITTER_EMAIL="$email" \
    git -C "$DEMO" commit -q -m "$message"
}

tag() {
  # tag <name> <iso-date>
  local name="$1" date="$2"
  GIT_COMMITTER_DATE="$date" \
  GIT_COMMITTER_NAME="$KIM" GIT_COMMITTER_EMAIL="$KIM_EMAIL" \
    git -C "$DEMO" tag -a "$name" -m "changelog-from-git $name"
}

# --- history up to v1.1.0 (4 commits) ---------------------------------------------------------
commit "2026-11-02T09:00:00+09:00" "$KIM" "$KIM_EMAIL" "chore: bootstrap project skeleton"
commit "2026-11-05T09:30:00+09:00" "$KIM" "$KIM_EMAIL" "feat(core): add markdown changelog generator"
commit "2026-11-10T14:00:00+09:00" "$ADA" "$ADA_EMAIL" "fix(parser): handle commits without a body"
commit "2026-11-18T11:15:00+09:00" "$KIM" "$KIM_EMAIL" "docs: add install instructions"
tag "v1.1.0" "2026-11-20T10:00:00+09:00"

# --- v1.1.0..HEAD (12 commits): breaking, feat, fix, perf, refactor, docs, test, chore, stray ---
commit "2026-11-24T09:00:00+09:00" "$KIM" "$KIM_EMAIL" \
  "feat(cli)!: rename --out to --output

BREAKING CHANGE: the --out flag was removed; use --output instead."
commit "2026-11-27T10:20:00+09:00" "$KIM" "$KIM_EMAIL" "feat(parser): support configurable commit types"
commit "2026-11-30T16:45:00+09:00" "$ADA" "$ADA_EMAIL" "fix: prevent crash on shallow clones"
commit "2026-12-03T09:10:00+09:00" "$KIM" "$KIM_EMAIL" "perf(xml): speed up release note rendering"
commit "2026-12-07T13:30:00+09:00" "$ADA" "$ADA_EMAIL" "refactor(core): extract commit model"
commit "2026-12-10T09:05:00+09:00" "$KIM" "$KIM_EMAIL" "docs(readme): document lint exit codes"
commit "2026-12-12T15:00:00+09:00" "$ADA" "$ADA_EMAIL" "test: add changelog fixtures"
commit "2026-12-15T09:40:00+09:00" "$KIM" "$KIM_EMAIL" "chore(deps): bump dev tooling."
commit "2026-12-18T11:00:00+09:00" "$KIM" "$KIM_EMAIL" \
  "feat(config): load settings from TOML

BREAKING CHANGE: config.yaml is no longer read; migrate settings to config.toml."
commit "2026-12-22T17:20:00+09:00" "$ADA" "$ADA_EMAIL" "Badly formatted commit message"
commit "2026-12-26T10:30:00+09:00" "$KIM" "$KIM_EMAIL" "feat(api): add json output format"
commit "2026-12-29T09:50:00+09:00" "$KIM" "$KIM_EMAIL" "fix(cli): return exit code 2 on missing repo"
tag "v1.2.0" "2026-12-29T18:00:00+09:00"

cd "$DEMO"

run() {
  $BIN "$@"
}

expect_exit() {
  local expected="$1"
  shift
  local status=0
  run "$@" >/dev/null 2>&1 || status=$?
  if [ "$status" -ne "$expected" ]; then
    echo "::error::expected exit $expected from '$*' but got $status" >&2
    exit 1
  fi
}

# 1) CHANGELOG draft: --from is auto-detected as the latest tag before HEAD (v1.1.0);
#    the version (1.2.0) and tag (v1.2.0) come from the tag pointing at HEAD.
expect_exit 0 generate --format markdown --output "$OUT_DIR/CHANGELOG.sample.md"
run generate --from v1.1.0 --format markdown >/dev/null   # explicit range gives the same result

# 2) GitHub release notes
expect_exit 0 release-notes --from v1.1.0 --format markdown --output "$OUT_DIR/release_notes.md"

# 3) machine-readable report
expect_exit 0 generate --from v1.1.0 --format json --output "$OUT_DIR/report.json"

# 4) commit message lint: exit 1 (one non-conventional header + one trailing period)
expect_exit 1 lint --from v1.1.0 --format text --output "$OUT_DIR/lint.txt"

# sanity checks: history up to v1.1.0 is clean; bad refs / repos are exit 2
expect_exit 0 lint --to v1.1.0
expect_exit 2 generate --from v9.9.9
expect_exit 2 generate /nonexistent/repo

echo "examples regenerated: CHANGELOG.sample.md release_notes.md report.json lint.txt"
