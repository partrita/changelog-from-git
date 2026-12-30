//! Commit message linting against the Conventional Commits specification.

use std::collections::BTreeMap;

use crate::commits::{Commit, STANDARD_TYPES};
use crate::json::{dump_pretty, JsonValue};
use crate::pytext::{char_len, clip_with_dots};
use crate::VERSION;

pub const MAX_HEADER_LENGTH: usize = 100;
pub const SUBJECT_CLIP: usize = 72;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintIssue {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitLint {
    pub commit: Commit,
    pub issues: Vec<LintIssue>,
}

impl CommitLint {
    pub fn passed(&self) -> bool {
        self.issues.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintResult {
    pub range_from: Option<String>,
    pub range_to: String,
    pub results: Vec<CommitLint>,
}

impl LintResult {
    pub fn checked(&self) -> usize {
        self.results.len()
    }

    pub fn failed(&self) -> usize {
        self.results.iter().filter(|r| !r.passed()).count()
    }

    pub fn passed(&self) -> usize {
        self.checked() - self.failed()
    }

    pub fn violations(&self) -> usize {
        self.results.iter().map(|r| r.issues.len()).sum()
    }

    pub fn ok(&self) -> bool {
        self.failed() == 0
    }

    pub fn by_code(&self) -> BTreeMap<String, usize> {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for result in &self.results {
            for issue in &result.issues {
                *counts.entry(issue.code.clone()).or_insert(0) += 1;
            }
        }
        counts
    }
}

/// Parse `--types feat,fix,...`; defaults to the standard Conventional Commits types.
pub fn parse_allowed_types(raw: Option<&str>) -> Vec<String> {
    match raw {
        None => STANDARD_TYPES.iter().map(|s| s.to_string()).collect(),
        Some(text) if text.trim().is_empty() => {
            STANDARD_TYPES.iter().map(|s| s.to_string()).collect()
        }
        Some(text) => text
            .split(',')
            .map(|part| part.trim())
            .filter(|part| !part.is_empty())
            .map(|part| part.to_string())
            .collect(),
    }
}

/// Check one commit's header against the Conventional Commits rules.
pub fn lint_commit(commit: &Commit, allowed_types: &[String]) -> Vec<LintIssue> {
    if !commit.conventional {
        return vec![LintIssue {
            code: "L001".to_string(),
            message: "header does not match `type(scope)!: description`".to_string(),
        }];
    }
    let mut issues: Vec<LintIssue> = Vec::new();
    let kind = commit.kind.clone().unwrap_or_default();
    if !allowed_types.iter().any(|allowed| allowed == &kind) {
        let mut sorted = allowed_types.to_vec();
        sorted.sort();
        issues.push(LintIssue {
            code: "L002".to_string(),
            message: format!(
                "type `{}` is not allowed (allowed: {})",
                kind,
                sorted.join(", ")
            ),
        });
    }
    if char_len(&commit.subject) > MAX_HEADER_LENGTH {
        issues.push(LintIssue {
            code: "L003".to_string(),
            message: format!(
                "header is {} characters (max {})",
                char_len(&commit.subject),
                MAX_HEADER_LENGTH
            ),
        });
    }
    if commit.description.ends_with('.') {
        issues.push(LintIssue {
            code: "L004".to_string(),
            message: "description ends with a period".to_string(),
        });
    }
    if commit.bang && commit.breaking_note.is_none() {
        issues.push(LintIssue {
            code: "L005".to_string(),
            message: "breaking change marked with `!` has no `BREAKING CHANGE:` footer".to_string(),
        });
    }
    issues
}

pub fn lint_commits(
    commits: Vec<Commit>,
    allowed_types: &[String],
    range_from: Option<String>,
    range_to: String,
) -> LintResult {
    let results: Vec<CommitLint> = commits
        .into_iter()
        .map(|commit| {
            let issues = lint_commit(&commit, allowed_types);
            CommitLint { commit, issues }
        })
        .collect();
    LintResult {
        range_from,
        range_to,
        results,
    }
}

pub fn render_lint_text(result: &LintResult) -> String {
    let start = result
        .range_from
        .clone()
        .unwrap_or_else(|| "beginning".to_string());
    let mut lines: Vec<String> = vec![format!(
        "changelog-from-git lint — {}..{} ({} commits)",
        start,
        result.range_to,
        result.checked()
    )];
    lines.push(String::new());
    for item in &result.results {
        let subject = clip_with_dots(&item.commit.subject, SUBJECT_CLIP);
        if item.passed() {
            lines.push(format!("{}  PASS  {}", item.commit.short_hash, subject));
        } else {
            let codes: Vec<&str> = item.issues.iter().map(|i| i.code.as_str()).collect();
            let messages: Vec<&str> = item.issues.iter().map(|i| i.message.as_str()).collect();
            lines.push(format!(
                "{}  FAIL  {}  {} — {}",
                item.commit.short_hash,
                codes.join(","),
                messages.join("; "),
                subject
            ));
        }
    }
    lines.push(String::new());
    lines.push("Summary".to_string());
    lines.push(format!("  commits checked : {}", result.checked()));
    lines.push(format!("  passed          : {}", result.passed()));
    lines.push(format!("  failed          : {}", result.failed()));
    if result.violations() > 0 {
        let counts: Vec<String> = result
            .by_code()
            .into_iter()
            .map(|(code, count)| format!("{} {}", code, count))
            .collect();
        lines.push(format!(
            "  violations      : {} ({})",
            result.violations(),
            counts.join(", ")
        ));
    } else {
        lines.push("  violations      : 0".to_string());
    }
    if result.ok() {
        lines.push(format!(
            "Result: PASS — {} commit(s) follow Conventional Commits",
            result.checked()
        ));
    } else {
        lines.push(format!(
            "Result: FAIL — {} commit(s) with {} violation(s)",
            result.failed(),
            result.violations()
        ));
    }
    lines.join("\n") + "\n"
}

fn issue_to_json(issue: &LintIssue) -> JsonValue {
    JsonValue::obj(vec![
        ("code", JsonValue::str(issue.code.clone())),
        ("message", JsonValue::str(issue.message.clone())),
    ])
}

fn commit_lint_to_json(item: &CommitLint) -> JsonValue {
    JsonValue::obj(vec![
        ("hash", JsonValue::str(item.commit.hash.clone())),
        ("short_hash", JsonValue::str(item.commit.short_hash.clone())),
        ("subject", JsonValue::str(item.commit.subject.clone())),
        ("conventional", JsonValue::Bool(item.commit.conventional)),
        ("passed", JsonValue::Bool(item.passed())),
        (
            "issues",
            JsonValue::arr(item.issues.iter().map(issue_to_json).collect()),
        ),
    ])
}

pub fn render_lint_json(result: &LintResult) -> String {
    let by_code_json = JsonValue::Object(
        result
            .by_code()
            .into_iter()
            .map(|(code, count)| (code, JsonValue::Int(count as i64)))
            .collect(),
    );
    let summary = JsonValue::obj(vec![
        ("checked", JsonValue::Int(result.checked() as i64)),
        ("passed", JsonValue::Int(result.passed() as i64)),
        ("failed", JsonValue::Int(result.failed() as i64)),
        ("violations", JsonValue::Int(result.violations() as i64)),
        ("by_code", by_code_json),
    ]);
    let data = JsonValue::obj(vec![
        ("tool", JsonValue::str("changelog-from-git")),
        ("version", JsonValue::str(VERSION)),
        ("document", JsonValue::str("lint")),
        (
            "range",
            JsonValue::obj(vec![
                ("from", JsonValue::opt_string(result.range_from.as_ref())),
                ("to", JsonValue::str(result.range_to.clone())),
            ]),
        ),
        ("passed", JsonValue::Bool(result.ok())),
        ("summary", summary),
        (
            "commits",
            JsonValue::arr(result.results.iter().map(commit_lint_to_json).collect()),
        ),
    ]);
    dump_pretty(&data) + "\n"
}

pub fn render_lint(result: &LintResult, fmt: &str) -> String {
    if fmt == "json" {
        return render_lint_json(result);
    }
    render_lint_text(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commits::parse_commit;
    use crate::gitio::RawCommit;

    fn make(subject: &str, body: &str, short: &str) -> Commit {
        parse_commit(&RawCommit {
            hash: format!("{}0", short),
            short_hash: short.to_string(),
            author_name: "Taeyoon Kim".to_string(),
            author_email: "kim@example.com".to_string(),
            date: "2026-01-01".to_string(),
            subject: subject.to_string(),
            body: body.to_string(),
        })
    }

    fn allowed() -> Vec<String> {
        parse_allowed_types(None)
    }

    fn codes(subject: &str, body: &str) -> Vec<String> {
        lint_commit(&make(subject, body, "abc1234"), &allowed())
            .into_iter()
            .map(|i| i.code)
            .collect()
    }

    #[test]
    fn valid_commits_pass() {
        let cases = [
            ("feat: add thing", ""),
            ("fix(parser): handle empty body", ""),
            (
                "feat(cli)!: rename flag",
                "BREAKING CHANGE: use --output instead.",
            ),
            ("perf: 25% faster", ""),
            ("docs(readme): document exit codes", ""),
            ("chore(deps): bump tooling", ""),
            (
                "feat(config): load toml",
                "BREAKING CHANGE: config.yaml is gone.",
            ),
        ];
        for (subject, body) in cases {
            assert!(codes(subject, body).is_empty(), "{}", subject);
        }
    }

    #[test]
    fn non_conventional_is_l001() {
        assert_eq!(codes("Badly formatted commit message", ""), vec!["L001"]);
        assert_eq!(codes("feat:missing space", ""), vec!["L001"]);
        assert_eq!(codes("feat(): empty scope", ""), vec!["L001"]);
    }

    #[test]
    fn unknown_type_is_l002() {
        assert_eq!(codes("wip: draft", ""), vec!["L002"]);
        assert_eq!(codes("Feat: uppercase", ""), vec!["L002"]);
        let feat_only = parse_allowed_types(Some("feat"));
        let issues = lint_commit(&make("fix: thing", "", "abc1234"), &feat_only);
        assert_eq!(issues[0].code, "L002");
        assert_eq!(
            issues[0].message,
            "type `fix` is not allowed (allowed: feat)"
        );
    }

    #[test]
    fn header_length_is_l003() {
        let ok = format!("feat: {}", "x".repeat(94));
        assert!(codes(&ok, "").is_empty());
        let long = format!("feat: {}", "x".repeat(95));
        assert_eq!(codes(&long, ""), vec!["L003"]);
        let issues = lint_commit(&make(&long, "", "abc1234"), &allowed());
        assert_eq!(issues[0].message, "header is 101 characters (max 100)");
    }

    #[test]
    fn trailing_period_is_l004() {
        assert_eq!(codes("fix: thing.", ""), vec!["L004"]);
        assert!(codes("fix: thing. more text", "").is_empty());
        assert!(codes("fix: thing", "").is_empty());
    }

    #[test]
    fn bang_without_footer_is_l005() {
        assert_eq!(codes("feat!: drop python 3.8", ""), vec!["L005"]);
        assert!(codes(
            "feat!: drop python 3.8",
            "BREAKING CHANGE: python 3.8 is unsupported."
        )
        .is_empty());
        assert!(codes(
            "feat: drop python 3.8",
            "BREAKING CHANGE: python 3.8 is unsupported."
        )
        .is_empty());
    }

    #[test]
    fn multiple_issues_in_one_commit() {
        assert_eq!(codes("wip: thing.", ""), vec!["L002", "L004"]);
    }

    #[test]
    fn allowed_types_parsing() {
        assert_eq!(parse_allowed_types(None), allowed());
        assert_eq!(parse_allowed_types(Some("")), allowed());
        assert_eq!(allowed().len(), 11);
        assert_eq!(
            parse_allowed_types(Some("feat, fix , deps")),
            vec!["feat", "fix", "deps"]
        );
    }

    #[test]
    fn lint_commits_summary_and_by_code() {
        let commits = vec![
            make("feat: one", "", "1111111"),
            make("fix: two.", "", "2222222"),
            make("bad message", "", "3333333"),
            make("wip: three", "", "4444444"),
        ];
        let result = lint_commits(
            commits,
            &allowed(),
            Some("v0.1.0".to_string()),
            "HEAD".to_string(),
        );
        assert_eq!(result.checked(), 4);
        assert_eq!(result.passed(), 1);
        assert_eq!(result.failed(), 3);
        assert_eq!(result.violations(), 3);
        assert!(!result.ok());
        let by_code: Vec<(String, usize)> = result.by_code().into_iter().collect();
        assert_eq!(
            by_code,
            vec![
                ("L001".to_string(), 1),
                ("L002".to_string(), 1),
                ("L004".to_string(), 1)
            ]
        );
    }

    #[test]
    fn lint_commits_all_pass() {
        let commits = vec![
            make("feat: one", "", "1111111"),
            make("fix: two", "", "2222222"),
        ];
        let result = lint_commits(commits, &allowed(), None, "HEAD".to_string());
        assert!(result.ok());
        assert!(result.by_code().is_empty());
    }

    #[test]
    fn lint_commits_empty() {
        let result = lint_commits(vec![], &allowed(), None, "HEAD".to_string());
        assert_eq!(result.checked(), 0);
        assert!(result.ok());
        let text = render_lint_text(&result);
        assert!(text.contains("Result: PASS — 0 commit(s) follow Conventional Commits"));
        assert!(text.contains("changelog-from-git lint — beginning..HEAD (0 commits)"));
    }

    #[test]
    fn render_lint_text_fail() {
        let commits = vec![
            make("feat: one", "", "1111111"),
            make("Bad message", "", "2222222"),
        ];
        let result = lint_commits(
            commits,
            &allowed(),
            Some("v0.1.0".to_string()),
            "HEAD".to_string(),
        );
        let text = render_lint_text(&result);
        assert!(text.contains("changelog-from-git lint — v0.1.0..HEAD (2 commits)"));
        assert!(text.contains("1111111  PASS  feat: one"));
        assert!(text.contains(
            "2222222  FAIL  L001  header does not match `type(scope)!: description` — Bad message"
        ));
        assert!(text.contains("commits checked : 2"));
        assert!(text.contains("passed          : 1"));
        assert!(text.contains("failed          : 1"));
        assert!(text.contains("violations      : 1 (L001 1)"));
        assert!(text.contains("Result: FAIL — 1 commit(s) with 1 violation(s)"));
    }

    #[test]
    fn render_lint_text_pass() {
        let commits = vec![
            make("feat: one", "", "1111111"),
            make("fix(api): two", "", "2222222"),
        ];
        let result = lint_commits(commits, &allowed(), None, "HEAD".to_string());
        let text = render_lint_text(&result);
        assert!(text.contains("changelog-from-git lint — beginning..HEAD (2 commits)"));
        assert!(text.contains("violations      : 0"));
        assert!(text.contains("Result: PASS — 2 commit(s) follow Conventional Commits"));
    }

    #[test]
    fn render_lint_text_clips_long_subject() {
        let subject = format!("feat: {}", "x".repeat(120));
        let result = lint_commits(
            vec![make(&subject, "", "1111111")],
            &allowed(),
            None,
            "HEAD".to_string(),
        );
        let text = render_lint_text(&result);
        assert!(text.contains("..."));
        assert!(!text.contains(&subject));
    }

    #[test]
    fn render_lint_json_structure() {
        let commits = vec![
            make("feat: one", "", "1111111"),
            make("Bad message", "", "2222222"),
        ];
        let result = lint_commits(
            commits,
            &allowed(),
            Some("v0.1.0".to_string()),
            "HEAD".to_string(),
        );
        let text = render_lint_json(&result);
        assert!(text.contains("\"tool\": \"changelog-from-git\""));
        assert!(text.contains("\"document\": \"lint\""));
        assert!(text.contains("\"from\": \"v0.1.0\""));
        assert!(text.contains("\"passed\": false"));
        assert!(text.contains("\"checked\": 2"));
        assert!(text.contains("\"short_hash\": \"2222222\""));
        assert!(text.contains("\"code\": \"L001\""));
        assert!(text.ends_with("\n"));
    }

    #[test]
    fn render_lint_dispatch() {
        let result = lint_commits(
            vec![make("feat: one", "", "1111111")],
            &allowed(),
            None,
            "HEAD".to_string(),
        );
        assert_eq!(render_lint(&result, "text"), render_lint_text(&result));
        assert_eq!(render_lint(&result, "json"), render_lint_json(&result));
    }
}
