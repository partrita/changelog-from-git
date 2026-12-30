//! End-to-end CLI tests ported from the v0.1.0 pytest suite (tests/test_*.py)
//! plus argparse-parity checks.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

const DEFAULT_DATE: &str = "2026-01-01T09:00:00+09:00";

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_changelog-from-git")
}

struct Tmp {
    path: PathBuf,
}

impl Tmp {
    fn new(tag: &str) -> Tmp {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path =
            std::env::temp_dir().join(format!("cfg_cli_{}_{}_{}", std::process::id(), tag, n));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Tmp { path }
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

struct Output {
    code: i32,
    stdout: String,
    stderr: String,
}

fn run_cli_in(args: &[&str], cwd: &Path) -> Output {
    let out = Command::new(bin())
        .args(args)
        .current_dir(cwd)
        .env_remove("COLUMNS")
        .output()
        .unwrap();
    Output {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn git_env(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir);
    cmd.args(args);
    for (key, value) in env {
        cmd.env(key, value);
    }
    let out = cmd.output().unwrap();
    Output {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn init_repo(path: &Path) {
    fs::create_dir_all(path).unwrap();
    let out = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(["init", "-q", "-b", "main"])
        .output()
        .unwrap();
    assert!(out.status.success());
    for (key, value) in [
        ("commit.gpgsign", "false"),
        ("tag.gpgsign", "false"),
        ("user.name", "Taeyoon Kim"),
        ("user.email", "kim@example.com"),
    ] {
        assert_eq!(git_env(path, &["config", key, value], &[]).code, 0);
    }
}

#[allow(clippy::too_many_arguments)]
fn add_commit_full(repo: &Path, message: &str, author: &str, email: &str, date: &str) -> String {
    let notes = repo.join("notes.txt");
    let previous = fs::read_to_string(&notes).unwrap_or_default();
    let first_line = message.lines().next().unwrap_or("");
    fs::write(&notes, format!("{}{}\n", previous, first_line)).unwrap();
    assert_eq!(git_env(repo, &["add", "notes.txt"], &[]).code, 0);
    let env = [
        ("GIT_AUTHOR_DATE", date),
        ("GIT_COMMITTER_DATE", date),
        ("GIT_AUTHOR_NAME", author),
        ("GIT_AUTHOR_EMAIL", email),
        ("GIT_COMMITTER_NAME", author),
        ("GIT_COMMITTER_EMAIL", email),
    ];
    let out = git_env(repo, &["commit", "-q", "-m", message], &env);
    assert_eq!(out.code, 0, "{}", out.stderr);
    git_env(repo, &["rev-parse", "HEAD"], &[])
        .stdout
        .trim()
        .to_string()
}

fn add_commit(repo: &Path, message: &str, date: &str) -> String {
    add_commit_full(repo, message, "Taeyoon Kim", "kim@example.com", date)
}

fn add_empty_commit(repo: &Path, message: &str, date: &str) -> String {
    let env = [
        ("GIT_AUTHOR_DATE", date),
        ("GIT_COMMITTER_DATE", date),
        ("GIT_AUTHOR_NAME", "Taeyoon Kim"),
        ("GIT_AUTHOR_EMAIL", "kim@example.com"),
        ("GIT_COMMITTER_NAME", "Taeyoon Kim"),
        ("GIT_COMMITTER_EMAIL", "kim@example.com"),
    ];
    let out = git_env(
        repo,
        &["commit", "-q", "--allow-empty", "-m", message],
        &env,
    );
    assert_eq!(out.code, 0, "{}", out.stderr);
    git_env(repo, &["rev-parse", "HEAD"], &[])
        .stdout
        .trim()
        .to_string()
}

fn add_tag(repo: &Path, name: &str, annotated: bool, date: &str) {
    let env = [
        ("GIT_COMMITTER_DATE", date),
        ("GIT_COMMITTER_NAME", "Taeyoon Kim"),
        ("GIT_COMMITTER_EMAIL", "kim@example.com"),
    ];
    let out = if annotated {
        git_env(
            repo,
            &["tag", "-a", name, "-m", &format!("{} release", name)],
            &env,
        )
    } else {
        git_env(repo, &["tag", name], &[])
    };
    assert_eq!(out.code, 0, "{}", out.stderr);
}

fn add_remote(repo: &Path, url: &str) {
    assert_eq!(
        git_env(repo, &["remote", "add", "origin", url], &[]).code,
        0
    );
}

/// A 8-commit repo with two tags: v0.2.0 at HEAD and v0.1.0 three commits earlier.
fn build_sample_repo(path: &Path, remote: Option<&str>) -> PathBuf {
    init_repo(path);
    add_commit(path, "chore: bootstrap", "2026-01-01T09:00:00+09:00");
    add_commit_full(
        path,
        "feat(core): add generator",
        "Ada Lovelace",
        "ada@example.com",
        "2026-01-02T09:00:00+09:00",
    );
    add_commit(
        path,
        "fix(parser): handle empty body",
        "2026-01-03T09:00:00+09:00",
    );
    add_tag(path, "v0.1.0", true, "2026-01-04T09:00:00+09:00");
    add_commit(
        path,
        "feat(cli)!: rename --out to --output\n\nBREAKING CHANGE: use --output instead.",
        "2026-01-05T09:00:00+09:00",
    );
    add_commit_full(
        path,
        "feat(api): add json format",
        "Ada Lovelace",
        "ada@example.com",
        "2026-01-06T09:00:00+09:00",
    );
    add_commit(
        path,
        "docs: document lint exit codes",
        "2026-01-07T09:00:00+09:00",
    );
    add_commit(path, "bad commit message", "2026-01-08T09:00:00+09:00");
    add_commit(
        path,
        "fix(api): escape pipe in cell.",
        "2026-01-09T09:00:00+09:00",
    );
    add_tag(path, "v0.2.0", true, "2026-01-10T09:00:00+09:00");
    if let Some(url) = remote {
        add_remote(path, url);
    }
    path.to_path_buf()
}

fn sample(tmp: &Tmp) -> PathBuf {
    build_sample_repo(&tmp.path.join("repo"), None)
}

// --------------------------------------------------------------------------- version / usage

#[test]
fn version_subcommand() {
    let tmp = Tmp::new("version");
    let out = run_cli_in(&["version"], &tmp.path);
    assert_eq!(out.code, 0);
    assert_eq!(out.stdout, "changelog-from-git 0.2.0\n");
    assert!(out.stderr.is_empty());
}

#[test]
fn version_flag() {
    let tmp = Tmp::new("version_flag");
    let out = run_cli_in(&["--version"], &tmp.path);
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("changelog-from-git 0.2.0"));
}

#[test]
fn unknown_subcommand_is_argparse_error() {
    let tmp = Tmp::new("unknown_sub");
    let out = run_cli_in(&["bogus"], &tmp.path);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains(
        "argument subcommand: invalid choice: 'bogus' (choose from generate, release-notes, lint, version)"
    ));
}

#[test]
fn no_subcommand_is_argparse_error() {
    let tmp = Tmp::new("no_sub");
    let out = run_cli_in(&[], &tmp.path);
    assert_eq!(out.code, 2);
    assert!(out
        .stderr
        .contains("the following arguments are required: subcommand"));
}

#[test]
fn invalid_format_is_argparse_error() {
    let tmp = Tmp::new("bad_format");
    let repo = sample(&tmp);
    let out = run_cli_in(
        &["generate", repo.to_str().unwrap(), "--format", "yaml"],
        &tmp.path,
    );
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains(
        "changelog-from-git generate: error: argument --format: invalid choice: 'yaml' (choose from markdown, json, text)"
    ));
}

#[test]
fn help_screens() {
    let tmp = Tmp::new("help");
    for (args, expected) in [
        (vec!["--help"], "usage: changelog-from-git [-h] [--version]"),
        (
            vec!["generate", "--help"],
            "usage: changelog-from-git generate [-h] [--from TAG]",
        ),
        (
            vec!["release-notes", "--help"],
            "usage: changelog-from-git release-notes [-h] [--from TAG]",
        ),
        (
            vec!["lint", "-h"],
            "usage: changelog-from-git lint [-h] [--from TAG]",
        ),
        (
            vec!["version", "--help"],
            "usage: changelog-from-git version [-h]",
        ),
    ] {
        let out = run_cli_in(&args, &tmp.path);
        assert_eq!(out.code, 0, "{:?}", args);
        assert!(out.stdout.starts_with(expected), "{:?}", args);
    }
}

#[test]
fn argparse_errors() {
    let tmp = Tmp::new("argparse");
    let cases: Vec<(Vec<&str>, &str)> = vec![
        (
            vec!["lint", "--format", "markdown"],
            "argument --format: invalid choice: 'markdown' (choose from text, json)",
        ),
        (
            vec!["generate", "--to"],
            "argument --to: expected one argument",
        ),
        (
            vec!["generate", "--version"],
            "argument --version: expected one argument",
        ),
        (
            vec!["generate", "--group-by", "bad"],
            "argument --group-by: invalid choice: 'bad' (choose from type, scope)",
        ),
        (vec!["generate", "a", "b"], "unrecognized arguments: b"),
        (
            vec!["generate", "--bogus"],
            "unrecognized arguments: --bogus",
        ),
        (vec!["version", "extra"], "unrecognized arguments: extra"),
    ];
    for (args, needle) in cases {
        let out = run_cli_in(&args, &tmp.path);
        assert_eq!(out.code, 2, "{:?}", args);
        assert!(out.stderr.contains(needle), "{:?}: {}", args, out.stderr);
    }
}

// --------------------------------------------------------------------------- generate

#[test]
fn generate_default_markdown() {
    let tmp = Tmp::new("gen_md");
    let repo = sample(&tmp);
    let out = run_cli_in(
        &["generate", repo.to_str().unwrap(), "--from", "v0.1.0"],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stderr.is_empty());
    assert!(out
        .stdout
        .starts_with("# Changelog\n\n## [0.2.0] - 2026-01-09\n"));
    assert!(out.stdout.contains("### ⚠ BREAKING CHANGES"));
    assert!(out.stdout.contains("### Added"));
    assert!(out.stdout.contains("### Other Changes"));
    assert!(out
        .stdout
        .contains("**5 commits · 2 contributors · 1 breaking change**"));
}

#[test]
fn generate_auto_detects_previous_tag() {
    let tmp = Tmp::new("gen_auto");
    let repo = sample(&tmp);
    let auto = run_cli_in(&["generate", repo.to_str().unwrap()], &tmp.path);
    let explicit = run_cli_in(
        &["generate", repo.to_str().unwrap(), "--from", "v0.1.0"],
        &tmp.path,
    );
    assert_eq!(auto.code, 0);
    assert_eq!(explicit.code, 0);
    assert_eq!(auto.stdout, explicit.stdout);
}

#[test]
fn generate_to_old_tag_has_no_previous_tag() {
    let tmp = Tmp::new("gen_old_tag");
    let repo = sample(&tmp);
    let out = run_cli_in(
        &["generate", repo.to_str().unwrap(), "--to", "v0.1.0"],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("## [0.1.0] - 2026-01-03"));
    assert!(out
        .stdout
        .contains("**3 commits · 2 contributors · 0 breaking changes**"));
    assert!(out.stdout.contains("- bootstrap"));
    assert!(!out.stdout.contains("BREAKING CHANGES"));
}

#[test]
fn generate_version_override() {
    let tmp = Tmp::new("gen_ver");
    let repo = sample(&tmp);
    let out = run_cli_in(
        &[
            "generate",
            repo.to_str().unwrap(),
            "--from",
            "v0.1.0",
            "--version",
            "9.9.9",
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("## [9.9.9] - 2026-01-09"));
}

#[test]
fn generate_unreleased_when_head_is_untagged() {
    let tmp = Tmp::new("gen_unreleased");
    let repo = sample(&tmp);
    add_commit(&repo, "feat: after the tag", "2026-01-11T09:00:00+09:00");
    let out = run_cli_in(
        &[
            "generate",
            repo.to_str().unwrap(),
            "--from",
            "v0.2.0",
            "--group-by",
            "scope",
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("## [Unreleased]"));
    assert!(out.stdout.contains("- after the tag"));
}

#[test]
fn generate_group_by_scope() {
    let tmp = Tmp::new("gen_scope");
    let repo = sample(&tmp);
    let out = run_cli_in(
        &[
            "generate",
            repo.to_str().unwrap(),
            "--from",
            "v0.1.0",
            "--group-by",
            "scope",
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("#### api"));
    assert!(out.stdout.contains("#### general"));
}

#[test]
fn generate_json() {
    let tmp = Tmp::new("gen_json");
    let repo = sample(&tmp);
    let out = run_cli_in(
        &[
            "generate",
            repo.to_str().unwrap(),
            "--from",
            "v0.1.0",
            "--to",
            "HEAD",
            "--format",
            "json",
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("\"document\": \"changelog\""));
    assert!(out
        .stdout
        .contains(&format!("\"repo\": \"{}\"", repo.to_str().unwrap())));
    assert!(out.stdout.contains("\"from\": \"v0.1.0\""));
    assert!(out.stdout.contains("\"to\": \"HEAD\""));
    assert!(out.stdout.contains("\"version\": \"0.2.0\""));
    assert!(out.stdout.contains("\"tag\": \"v0.2.0\""));
    assert!(out.stdout.contains("\"title\": \"0.2.0\""));
    assert!(out.stdout.contains("\"date\": \"2026-01-09\""));
    assert!(out.stdout.contains("\"commits\": 5"));
    assert!(out.stdout.contains("\"conventional\": 4"));
    assert!(out.stdout.contains("\"non_conventional\": 1"));
    assert!(out.stdout.contains("\"breaking\": 1"));
    assert!(out.stdout.contains("\"contributors\": 2"));
    assert!(out.stdout.contains("\"docs\": 1"));
    assert!(out.stdout.contains("\"feat\": 2"));
    assert!(out.stdout.contains("\"fix\": 1"));
    assert!(out
        .stdout
        .contains("\"description\": \"rename --out to --output\""));
    assert!(out.stdout.contains("\"heading\": \"Added\""));
    assert!(out.stdout.contains("\"heading\": \"Documentation\""));
    assert!(out.stdout.contains("\"subject\": \"bad commit message\""));
    assert!(out.stdout.contains("\"repository\": null"));
    assert!(out.stdout.contains("\"compare\": null"));
}

#[test]
fn generate_text() {
    let tmp = Tmp::new("gen_text");
    let repo = sample(&tmp);
    let out = run_cli_in(
        &[
            "generate",
            repo.to_str().unwrap(),
            "--from",
            "v0.1.0",
            "--format",
            "text",
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.starts_with("Release 0.2.0 (2026-01-09)\n"));
    assert!(out.stdout.contains("BREAKING CHANGES"));
    assert!(out.stdout.contains("ADDED"));
    assert!(out.stdout.contains("CONTRIBUTORS"));
}

#[test]
fn generate_output_file_and_error() {
    let tmp = Tmp::new("gen_output");
    let repo = sample(&tmp);
    let out_file = tmp.path.join("out").join("CHANGELOG.md");
    let out = run_cli_in(
        &[
            "generate",
            repo.to_str().unwrap(),
            "--from",
            "v0.1.0",
            "--output",
            out_file.to_str().unwrap(),
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.is_empty());
    assert!(out
        .stderr
        .contains(&format!("wrote {}", out_file.to_str().unwrap())));
    assert!(fs::read_to_string(&out_file)
        .unwrap()
        .starts_with("# Changelog"));

    // output pointing at a directory: exit 2
    let out = run_cli_in(
        &[
            "generate",
            repo.to_str().unwrap(),
            "--output",
            tmp.path.to_str().unwrap(),
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("cannot write"));
    assert!(out.stderr.contains("Is a directory"));
}

#[test]
fn generate_empty_range() {
    let tmp = Tmp::new("gen_empty");
    let repo = sample(&tmp);
    let out = run_cli_in(
        &[
            "generate",
            repo.to_str().unwrap(),
            "--from",
            "HEAD",
            "--to",
            "HEAD",
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("_No commits in range._"));
}

// --------------------------------------------------------------------------- release-notes

#[test]
fn release_notes_markdown() {
    let tmp = Tmp::new("notes_md");
    let repo = sample(&tmp);
    let out = run_cli_in(
        &["release-notes", repo.to_str().unwrap(), "--from", "v0.1.0"],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.starts_with("## v0.2.0 — 2026-01-09\n"));
    assert!(out
        .stdout
        .contains("**5 commits · 2 contributors · 1 breaking change** · range `v0.1.0`...`HEAD`"));
    assert!(out.stdout.contains("### ⚠️ Breaking Changes"));
    assert!(out.stdout.contains("### ✨ Added"));
    assert!(out.stdout.contains("**Range**: `v0.1.0`...`HEAD`"));
}

#[test]
fn release_notes_with_github_remote() {
    let tmp = Tmp::new("notes_remote");
    let repo = build_sample_repo(
        &tmp.path.join("repo"),
        Some("https://github.com/acme/demo.git"),
    );
    let out = run_cli_in(
        &["release-notes", repo.to_str().unwrap(), "--from", "v0.1.0"],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out
        .stdout
        .contains("**Full Changelog**: https://github.com/acme/demo/compare/v0.1.0...HEAD"));
    assert!(out
        .stdout
        .contains("](https://github.com/acme/demo/commit/"));
    assert!(!out.stdout.contains("**Range**"));
}

#[test]
fn release_notes_json_document_kind_and_version_override() {
    let tmp = Tmp::new("notes_json");
    let repo = sample(&tmp);
    let out = run_cli_in(
        &[
            "release-notes",
            repo.to_str().unwrap(),
            "--from",
            "v0.1.0",
            "--format",
            "json",
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("\"document\": \"release-notes\""));

    let out = run_cli_in(
        &[
            "release-notes",
            repo.to_str().unwrap(),
            "--from",
            "v0.1.0",
            "--version",
            "1.0.0",
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.starts_with("## v1.0.0 — 2026-01-09\n"));
}

#[test]
fn release_notes_output_file() {
    let tmp = Tmp::new("notes_output");
    let repo = sample(&tmp);
    let out_file = tmp.path.join("notes.md");
    let out = run_cli_in(
        &[
            "release-notes",
            repo.to_str().unwrap(),
            "--from",
            "v0.1.0",
            "--output",
            out_file.to_str().unwrap(),
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.is_empty());
    assert!(out.stderr.contains(out_file.to_str().unwrap()));
    assert!(fs::read_to_string(&out_file)
        .unwrap()
        .starts_with("## v0.2.0"));
}

// --------------------------------------------------------------------------- lint

#[test]
fn lint_pass() {
    let tmp = Tmp::new("lint_pass");
    let repo = sample(&tmp);
    let out = run_cli_in(
        &["lint", repo.to_str().unwrap(), "--to", "v0.1.0"],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out
        .stdout
        .contains("Result: PASS — 3 commit(s) follow Conventional Commits"));
    assert!(out.stdout.contains("PASS  chore: bootstrap"));
}

#[test]
fn lint_fail() {
    let tmp = Tmp::new("lint_fail");
    let repo = sample(&tmp);
    let out = run_cli_in(
        &["lint", repo.to_str().unwrap(), "--from", "v0.1.0"],
        &tmp.path,
    );
    assert_eq!(out.code, 1);
    assert!(out.stderr.is_empty());
    assert!(out
        .stdout
        .contains("changelog-from-git lint — v0.1.0..HEAD (5 commits)"));
    assert!(out.stdout.contains("FAIL  L004"));
    assert!(out.stdout.contains("FAIL  L001  header does not match"));
    assert!(out.stdout.contains("commits checked : 5"));
    assert!(out.stdout.contains("passed          : 3"));
    assert!(out.stdout.contains("failed          : 2"));
    assert!(out.stdout.contains("violations      : 2 (L001 1, L004 1)"));
    assert!(out
        .stdout
        .contains("Result: FAIL — 2 commit(s) with 2 violation(s)"));
}

#[test]
fn lint_json() {
    let tmp = Tmp::new("lint_json");
    let repo = sample(&tmp);
    let out = run_cli_in(
        &[
            "lint",
            repo.to_str().unwrap(),
            "--from",
            "v0.1.0",
            "--format",
            "json",
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 1);
    assert!(out.stdout.contains("\"document\": \"lint\""));
    assert!(out.stdout.contains("\"from\": \"v0.1.0\""));
    assert!(out.stdout.contains("\"to\": \"HEAD\""));
    assert!(out.stdout.contains("\"passed\": false"));
    assert!(out.stdout.contains("\"checked\": 5"));
    assert_eq!(out.stdout.matches("\"short_hash\":").count(), 5);
}

#[test]
fn lint_custom_types() {
    let tmp = Tmp::new("lint_types");
    let repo = tmp.path.join("custom");
    init_repo(&repo);
    add_commit(&repo, "feat: base", "2026-01-01T09:00:00+09:00");
    add_commit(&repo, "deps: bump tooling", "2026-01-02T09:00:00+09:00");
    let out = run_cli_in(&["lint", repo.to_str().unwrap()], &tmp.path);
    assert_eq!(out.code, 1);
    assert!(out.stdout.contains("L002"));
    let out = run_cli_in(
        &["lint", repo.to_str().unwrap(), "--types", "feat,deps"],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("Result: PASS"));
}

#[test]
fn lint_output_file() {
    let tmp = Tmp::new("lint_output");
    let repo = sample(&tmp);
    let out_file = tmp.path.join("lint.txt");
    let out = run_cli_in(
        &[
            "lint",
            repo.to_str().unwrap(),
            "--from",
            "v0.1.0",
            "--output",
            out_file.to_str().unwrap(),
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 1);
    assert!(out.stdout.is_empty());
    assert!(out.stderr.contains(out_file.to_str().unwrap()));
    assert!(fs::read_to_string(&out_file)
        .unwrap()
        .contains("Result: FAIL"));
}

// --------------------------------------------------------------------------- repo errors / discovery

#[test]
fn missing_repo_path_is_error_two() {
    let tmp = Tmp::new("missing_repo");
    let out = run_cli_in(
        &[
            "generate",
            tmp.path.join("does-not-exist").to_str().unwrap(),
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 2);
    assert!(out.stdout.is_empty());
    assert!(out.stderr.contains("repository path not found"));
}

#[test]
fn not_a_git_repo_is_error_two() {
    let tmp = Tmp::new("not_git");
    let plain = tmp.path.join("plain");
    fs::create_dir_all(&plain).unwrap();
    let out = run_cli_in(&["generate", plain.to_str().unwrap()], &tmp.path);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("not a git repository"));
}

#[test]
fn file_path_is_not_a_directory() {
    let tmp = Tmp::new("file_repo");
    let file = tmp.path.join("file.txt");
    fs::write(&file, "x").unwrap();
    let out = run_cli_in(&["generate", file.to_str().unwrap()], &tmp.path);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("not a directory"));
}

#[test]
fn unknown_refs_are_error_two() {
    let tmp = Tmp::new("unknown_ref");
    let repo = sample(&tmp);
    let out = run_cli_in(
        &["generate", repo.to_str().unwrap(), "--from", "v9.9.9"],
        &tmp.path,
    );
    assert_eq!(out.code, 2);
    assert!(out.stdout.is_empty());
    assert!(out.stderr.contains("unknown revision: v9.9.9"));
    let out = run_cli_in(&["lint", repo.to_str().unwrap(), "--to", "nope"], &tmp.path);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("unknown revision: nope"));
}

#[test]
fn repo_path_defaults_to_cwd() {
    let tmp = Tmp::new("cwd_repo");
    let repo = sample(&tmp);
    let out = run_cli_in(&["generate", "--from", "v0.1.0", "--format", "json"], &repo);
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("\"repo\": \".\""));
}

#[test]
fn list_commits_and_merges_and_tags() {
    let tmp = Tmp::new("merges");
    let repo = tmp.path.join("merge-repo");
    init_repo(&repo);
    add_empty_commit(&repo, "feat: base", "2026-01-01T09:00:00+09:00");
    assert_eq!(
        git_env(&repo, &["checkout", "-q", "-b", "feature"], &[]).code,
        0
    );
    add_empty_commit(&repo, "feat: branch work", "2026-01-02T09:00:00+09:00");
    assert_eq!(git_env(&repo, &["checkout", "-q", "main"], &[]).code, 0);
    add_empty_commit(&repo, "fix: main work", "2026-01-03T09:00:00+09:00");
    let env = [
        ("GIT_AUTHOR_DATE", "2026-01-04T09:00:00+09:00"),
        ("GIT_COMMITTER_DATE", "2026-01-04T09:00:00+09:00"),
        ("GIT_AUTHOR_NAME", "Taeyoon Kim"),
        ("GIT_AUTHOR_EMAIL", "kim@example.com"),
        ("GIT_COMMITTER_NAME", "Taeyoon Kim"),
        ("GIT_COMMITTER_EMAIL", "kim@example.com"),
    ];
    let merged = git_env(
        &repo,
        &[
            "merge",
            "-q",
            "--no-ff",
            "-m",
            "Merge branch 'feature'",
            "feature",
        ],
        &env,
    );
    assert_eq!(merged.code, 0, "{}", merged.stderr);
    let out = run_cli_in(
        &["generate", repo.to_str().unwrap(), "--format", "json"],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    // oldest first, merge excluded
    let base = out.stdout.find("feat: base").unwrap();
    let branch = out.stdout.find("feat: branch work").unwrap();
    let main = out.stdout.find("fix: main work").unwrap();
    assert!(base < branch && branch < main);
    assert!(!out.stdout.contains("Merge branch"));
}

#[test]
fn lightweight_and_multiple_tags_at_head() {
    let tmp = Tmp::new("tags");
    let repo = tmp.path.join("light");
    init_repo(&repo);
    add_commit(&repo, "feat: one", "2026-01-01T09:00:00+09:00");
    add_tag(&repo, "v1.0.0", true, "2026-01-02T09:00:00+09:00");
    add_tag(&repo, "latest", false, "2026-01-02T09:00:00+09:00");
    add_commit(&repo, "feat: two", "2026-01-03T09:00:00+09:00");
    // previous_tag resolves the tag at the earlier commit (lightweight resolved to commit)
    let out = run_cli_in(
        &["generate", repo.to_str().unwrap(), "--format", "json"],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    // tags_at(HEAD) is empty (HEAD is one commit after the tags) -> previous tag is "latest" or "v1.0.0"
    assert!(
        out.stdout.contains("\"from\": \"latest\"") || out.stdout.contains("\"from\": \"v1.0.0\"")
    );
    assert!(out.stdout.contains("feat: two"));
    assert!(!out.stdout.contains("feat: one\""));

    // --to v1.0.0: to_ref is in tags_at -> tag = to_ref, version normalised
    let out = run_cli_in(
        &[
            "generate",
            repo.to_str().unwrap(),
            "--to",
            "v1.0.0",
            "--format",
            "json",
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("\"tag\": \"v1.0.0\""));
    assert!(out.stdout.contains("\"version\": \"1.0.0\""));
}

#[test]
fn github_remote_variants() {
    for url in [
        "https://github.com/partrita/changelog-from-git.git",
        "git@github.com:partrita/changelog-from-git.git",
        "ssh://git@github.com/partrita/changelog-from-git.git",
    ] {
        let tmp = Tmp::new("remote_variant");
        let repo = build_sample_repo(&tmp.path.join("repo"), Some(url));
        let out = run_cli_in(
            &["release-notes", repo.to_str().unwrap(), "--from", "v0.1.0"],
            &tmp.path,
        );
        assert_eq!(out.code, 0);
        assert!(
            out.stdout
                .contains("https://github.com/partrita/changelog-from-git/compare/v0.1.0...HEAD"),
            "{}",
            url
        );
    }
    // non-GitHub remote -> no links
    let tmp = Tmp::new("remote_gitlab");
    let repo = build_sample_repo(&tmp.path.join("repo"), Some("https://gitlab.com/x/y.git"));
    let out = run_cli_in(
        &[
            "generate",
            repo.to_str().unwrap(),
            "--from",
            "v0.1.0",
            "--format",
            "json",
        ],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("\"repository\": null"));
    assert!(out.stdout.contains("\"compare\": null"));
}

#[test]
fn long_footer_and_multiline_body_roundtrip() {
    let tmp = Tmp::new("footer");
    let repo = tmp.path.join("repo");
    init_repo(&repo);
    add_commit(&repo, "feat: base", "2026-01-01T09:00:00+09:00");
    add_commit(
        &repo,
        "feat(config): load toml\n\nBREAKING CHANGE: first line\ncontinued line\nRefs: #12",
        "2026-01-02T09:00:00+09:00",
    );
    let out = run_cli_in(
        &["generate", repo.to_str().unwrap(), "--format", "json"],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out
        .stdout
        .contains("\"breaking_note\": \"first line continued line\""));
}

#[test]
fn unicode_commit_messages() {
    let tmp = Tmp::new("unicode");
    let repo = tmp.path.join("repo");
    init_repo(&repo);
    let first = add_commit_full(
        &repo,
        "feat(한글): 지원 추가",
        "김태윤",
        "taeyun@example.com",
        "2026-01-01T09:00:00+09:00",
    );
    assert_eq!(first.len(), 40);
    add_commit_full(
        &repo,
        "fix: ASCII 뒤 한글 메시지",
        "김태윤",
        "taeyun@example.com",
        "2026-01-02T09:00:00+09:00",
    );
    let out = run_cli_in(&["generate", repo.to_str().unwrap()], &tmp.path);
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("- **한글**: 지원 추가"));
    assert!(out.stdout.contains("- 김태윤"));
    let out = run_cli_in(
        &["generate", repo.to_str().unwrap(), "--format", "json"],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("\"name\": \"김태윤\""));
}

#[test]
fn lint_long_subject_and_cli_dispatch() {
    let tmp = Tmp::new("lint_long");
    let repo = tmp.path.join("repo");
    init_repo(&repo);
    let subject = format!("feat: {}", "가".repeat(120));
    add_commit(&repo, &subject, "2026-01-01T09:00:00+09:00");
    let out = run_cli_in(&["lint", repo.to_str().unwrap()], &tmp.path);
    assert_eq!(out.code, 1);
    assert!(out.stdout.contains("L003"));
    assert!(out.stdout.contains("..."));
    assert!(!out.stdout.contains(&subject));
}

#[test]
fn default_date_constant_is_used() {
    // port of tests/helpers.py DEFAULT_DATE sanity
    let tmp = Tmp::new("default_date");
    let repo = tmp.path.join("repo");
    init_repo(&repo);
    add_commit(&repo, "feat: dated", DEFAULT_DATE);
    let out = run_cli_in(
        &["generate", repo.to_str().unwrap(), "--format", "json"],
        &tmp.path,
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("\"date\": \"2026-01-01\""));
}
