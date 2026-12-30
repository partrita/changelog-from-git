//! Example regeneration test and committed-example checks for changelog-from-git.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn committed_examples_are_well_formed() {
    let root = repo_root();
    let json = fs::read_to_string(root.join("examples/report.json")).unwrap();
    assert!(json.starts_with("{\n  \"tool\": \"changelog-from-git\",\n  \"version\": \"0.2.0\""));
    assert!(json.contains("\"repo\": \".\""));
    assert!(json.contains("\"from\": \"v1.1.0\""));
    assert!(json.contains("\"to\": \"HEAD\""));
    assert!(json.contains("\"version\": \"1.2.0\""));
    assert!(json.contains("\"tag\": \"v1.2.0\""));
    assert!(json.contains("\"title\": \"1.2.0\""));
    assert!(json.contains("\"date\": \"2026-12-29\""));
    assert!(json.contains("\"commits\": 12"));
    assert!(json.contains("\"conventional\": 11"));
    assert!(json.contains("\"non_conventional\": 1"));
    assert!(json.contains("\"breaking\": 2"));
    assert!(json.contains("\"contributors\": 2"));
    assert!(json.contains("\"chore\": 1"));
    assert!(json.contains("\"docs\": 1"));
    assert!(json.contains("\"feat\": 4"));
    assert!(json.contains("\"fix\": 2"));
    assert!(json.contains("\"perf\": 1"));
    assert!(json.contains("\"refactor\": 1"));
    assert!(json.contains("\"test\": 1"));
    assert!(json.contains("\"description\": \"rename --out to --output\""));
    assert!(json.contains("\"description\": \"load settings from TOML\""));
    assert!(json.contains("\"heading\": \"Added\""));
    assert!(json.contains("\"heading\": \"Changed\""));
    assert!(json.contains("\"heading\": \"Performance\""));
    assert!(json.contains("\"heading\": \"Fixed\""));
    assert!(json.contains("\"heading\": \"Documentation\""));
    assert!(json.contains("\"heading\": \"Tests\""));
    assert!(json.contains("\"heading\": \"Chores\""));
    assert!(json.contains("\"subject\": \"Badly formatted commit message\""));
    assert!(json.contains("\"name\": \"Taeyoon Kim\""));
    assert!(json.contains("\"name\": \"Ada Lovelace\""));

    let changelog = fs::read_to_string(root.join("examples/CHANGELOG.sample.md")).unwrap();
    assert!(changelog.starts_with("# Changelog\n\n## [1.2.0] - 2026-12-29\n"));
    assert!(changelog.contains("### ⚠ BREAKING CHANGES"));
    assert!(changelog.contains("**cli**: rename --out to --output"));
    assert!(changelog.contains("the --out flag was removed; use --output instead."));
    assert!(changelog.contains("### Added"));
    assert!(changelog.contains("### Fixed"));
    assert!(changelog.contains("### Other Changes"));
    assert!(changelog.contains("### Contributors"));
    assert!(changelog.contains("**12 commits · 2 contributors · 2 breaking changes**"));

    let notes = fs::read_to_string(root.join("examples/release_notes.md")).unwrap();
    assert!(notes.starts_with("## v1.2.0 — 2026-12-29\n"));
    assert!(notes.contains(
        "**12 commits · 2 contributors · 2 breaking changes** · range `v1.1.0`...`HEAD`"
    ));
    assert!(notes.contains("### ⚠️ Breaking Changes"));
    assert!(notes.contains("### ✨ Added"));
    assert!(notes.contains("**Range**: `v1.1.0`...`HEAD`"));
    assert!(!notes.contains("Full Changelog"));

    let lint = fs::read_to_string(root.join("examples/lint.txt")).unwrap();
    assert!(lint.contains("changelog-from-git lint — v1.1.0..HEAD (12 commits)"));
    assert!(lint.contains("FAIL  L001"));
    assert!(lint.contains("FAIL  L004"));
    assert!(lint.contains("commits checked : 12"));
    assert!(lint.contains("passed          : 10"));
    assert!(lint.contains("failed          : 2"));
    assert!(lint.contains("violations      : 2 (L001 1, L004 1)"));
    assert!(lint.contains("Result: FAIL — 2 commit(s) with 2 violation(s)"));
}

#[test]
fn demo_script_regenerates_examples_with_binary() {
    let tmp = std::env::temp_dir().join(format!("cfg_examples_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let out_dir = tmp.join("out");
    fs::create_dir_all(&out_dir).unwrap();
    let out = Command::new("bash")
        .arg(repo_root().join("examples/run_demo.sh"))
        .current_dir(&tmp)
        .env("CHANGELOG_DEMO_OUT", &out_dir)
        .env(
            "CHANGELOG_FROM_GIT_BIN",
            env!("CARGO_BIN_EXE_changelog-from-git"),
        )
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "run_demo.sh failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    for name in [
        "CHANGELOG.sample.md",
        "release_notes.md",
        "report.json",
        "lint.txt",
    ] {
        let fresh = fs::read_to_string(out_dir.join(name)).unwrap();
        let committed = fs::read_to_string(repo_root().join("examples").join(name)).unwrap();
        assert_eq!(
            fresh, committed,
            "{name} is stale — rerun examples/run_demo.sh"
        );
    }
    let _ = fs::remove_dir_all(&tmp);
}
