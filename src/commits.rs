//! Conventional Commit parsing and the changelog data model.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;

use crate::gitio::RawCommit;
use crate::pytext::{py_strip, splitlines};

pub const STANDARD_TYPES: [&str; 11] = [
    "feat", "fix", "perf", "refactor", "docs", "test", "chore", "build", "ci", "style", "revert",
];

static HEADER_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?P<type>[a-zA-Z]+)(?:\((?P<scope>[^()\r\n]+)\))?(?P<breaking>!)?: (?P<description>\S.*)$",
    )
    .expect("valid header regex")
});

static BREAKING_LINE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^BREAKING[ -]CHANGE:\s*(.*)$").expect("valid breaking regex"));

static FOOTER_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:BREAKING[ -]CHANGE|[A-Za-z][A-Za-z-]*)(?:: | #)").expect("valid footer regex")
});

pub const SECTION_ORDER: [&str; 9] = [
    "Added",
    "Changed",
    "Performance",
    "Fixed",
    "Documentation",
    "Tests",
    "Build & CI",
    "Chores",
    "Reverted",
];

pub const OTHER_HEADING: &str = "Other Changes";

pub fn type_to_section(kind: &str) -> Option<&'static str> {
    match kind {
        "feat" => Some("Added"),
        "fix" => Some("Fixed"),
        "perf" => Some("Performance"),
        "refactor" | "style" => Some("Changed"),
        "docs" => Some("Documentation"),
        "test" => Some("Tests"),
        "build" | "ci" => Some("Build & CI"),
        "chore" => Some("Chores"),
        "revert" => Some("Reverted"),
        _ => None,
    }
}

pub fn section_types(heading: &str) -> Vec<&'static str> {
    match heading {
        "Added" => vec!["feat"],
        "Changed" => vec!["refactor", "style"],
        "Performance" => vec!["perf"],
        "Fixed" => vec!["fix"],
        "Documentation" => vec!["docs"],
        "Tests" => vec!["test"],
        "Build & CI" => vec!["build", "ci"],
        "Chores" => vec!["chore"],
        "Reverted" => vec!["revert"],
        _ => Vec::new(),
    }
}

pub fn is_standard_type(kind: &str) -> bool {
    STANDARD_TYPES.contains(&kind)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub hash: String,
    pub short_hash: String,
    pub author_name: String,
    pub author_email: String,
    pub date: String,
    pub subject: String,
    pub body: String,
    pub kind: Option<String>,
    pub scope: Option<String>,
    pub description: String,
    pub breaking: bool,
    pub bang: bool,
    pub breaking_note: Option<String>,
    pub conventional: bool,
    pub known_type: bool,
}

impl Commit {
    pub fn section(&self) -> &'static str {
        if !self.conventional {
            return OTHER_HEADING;
        }
        match self.kind.as_deref() {
            Some(kind) => type_to_section(kind).unwrap_or(OTHER_HEADING),
            None => OTHER_HEADING,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contributor {
    pub name: String,
    pub email: String,
    pub commits: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub heading: String,
    pub types: Vec<&'static str>,
    pub commits: Vec<Commit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub commits: usize,
    pub conventional: usize,
    pub non_conventional: usize,
    pub breaking: usize,
    pub contributors: usize,
    pub by_type: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changelog {
    pub document: String,
    pub repo: String,
    pub from_ref: Option<String>,
    pub from_sha: Option<String>,
    pub to_ref: String,
    pub to_sha: String,
    pub version: Option<String>,
    pub tag: Option<String>,
    pub date: String,
    pub commits: Vec<Commit>,
    pub breaking: Vec<Commit>,
    pub sections: Vec<Section>,
    pub other: Vec<Commit>,
    pub contributors: Vec<Contributor>,
    pub compare_url: Option<String>,
    pub repository_url: Option<String>,
    pub commit_url_template: Option<String>,
}

impl Changelog {
    pub fn title(&self) -> String {
        self.version
            .clone()
            .unwrap_or_else(|| "Unreleased".to_string())
    }

    pub fn commit_url(&self, commit: &Commit) -> Option<String> {
        self.commit_url_template
            .as_ref()
            .map(|template| template.replace("{sha}", &commit.hash))
    }

    pub fn summary(&self) -> Summary {
        let mut by_type: BTreeMap<String, usize> = BTreeMap::new();
        let mut conventional = 0usize;
        for commit in &self.commits {
            if commit.conventional {
                conventional += 1;
                if let Some(kind) = &commit.kind {
                    *by_type.entry(kind.clone()).or_insert(0) += 1;
                }
            }
        }
        Summary {
            commits: self.commits.len(),
            conventional,
            non_conventional: self.commits.len() - conventional,
            breaking: self.breaking.len(),
            contributors: self.contributors.len(),
            by_type,
        }
    }
}

/// Return the text of a `BREAKING CHANGE:` / `BREAKING-CHANGE:` footer, if any.
pub fn extract_breaking_note(body: &str) -> Option<String> {
    let lines = splitlines(body);
    for (index, line) in lines.iter().enumerate() {
        let caps = match BREAKING_LINE_RE.captures(py_strip(line)) {
            Some(caps) => caps,
            None => continue,
        };
        let mut parts: Vec<String> = Vec::new();
        let first = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        if !py_strip(first).is_empty() {
            parts.push(py_strip(first).to_string());
        }
        for follow in &lines[index + 1..] {
            let stripped = py_strip(follow);
            if stripped.is_empty() || FOOTER_RE.is_match(stripped) {
                break;
            }
            parts.push(stripped.to_string());
        }
        return if parts.is_empty() {
            None
        } else {
            Some(parts.join(" "))
        };
    }
    None
}

/// Parse one raw commit into a Commit (never fails).
pub fn parse_commit(raw: &RawCommit) -> Commit {
    let note = extract_breaking_note(&raw.body);
    let caps = match HEADER_RE.captures(&raw.subject) {
        Some(caps) => caps,
        None => {
            return Commit {
                hash: raw.hash.clone(),
                short_hash: raw.short_hash.clone(),
                author_name: raw.author_name.clone(),
                author_email: raw.author_email.clone(),
                date: raw.date.clone(),
                subject: raw.subject.clone(),
                body: raw.body.clone(),
                kind: None,
                scope: None,
                description: raw.subject.clone(),
                breaking: note.is_some(),
                bang: false,
                breaking_note: note,
                conventional: false,
                known_type: false,
            };
        }
    };
    let kind = caps["type"].to_string();
    let scope = caps.name("scope").map(|m| m.as_str().to_string());
    let bang = caps.name("breaking").is_some();
    let description = py_strip(&caps["description"]).to_string();
    let known_type = is_standard_type(&kind);
    Commit {
        hash: raw.hash.clone(),
        short_hash: raw.short_hash.clone(),
        author_name: raw.author_name.clone(),
        author_email: raw.author_email.clone(),
        date: raw.date.clone(),
        subject: raw.subject.clone(),
        body: raw.body.clone(),
        kind: Some(kind),
        scope,
        description,
        breaking: bang || note.is_some(),
        bang,
        breaking_note: note,
        conventional: true,
        known_type,
    }
}

fn commit_sort_key(commit: &Commit) -> (String, String, String) {
    (
        commit.scope.clone().unwrap_or_default(),
        commit.description.to_lowercase(),
        commit.short_hash.clone(),
    )
}

pub struct BuildChangelogParams {
    pub document: String,
    pub repo: String,
    pub from_ref: Option<String>,
    pub from_sha: Option<String>,
    pub to_ref: String,
    pub to_sha: String,
    pub version: Option<String>,
    pub tag: Option<String>,
    pub date: String,
    pub compare_url: Option<String>,
    pub repository_url: Option<String>,
    pub commit_url_template: Option<String>,
}

/// Group parsed commits into breaking changes, Keep a Changelog sections and an Other bucket.
pub fn build_changelog(commits: Vec<Commit>, params: BuildChangelogParams) -> Changelog {
    let mut breaking: Vec<Commit> = commits.iter().filter(|c| c.breaking).cloned().collect();
    breaking.sort_by_key(commit_sort_key);

    let mut sections: Vec<Section> = Vec::new();
    for heading in SECTION_ORDER {
        let mut members: Vec<Commit> = commits
            .iter()
            .filter(|c| c.conventional && !c.breaking && c.section() == heading)
            .cloned()
            .collect();
        if !members.is_empty() {
            members.sort_by_key(commit_sort_key);
            sections.push(Section {
                heading: heading.to_string(),
                types: section_types(heading),
                commits: members,
            });
        }
    }

    let mut other: Vec<Commit> = commits
        .iter()
        .filter(|c| !c.conventional || (!c.known_type && !c.breaking))
        .cloned()
        .collect();
    // keep chronological order for the "Other" bucket
    let mut order: Vec<(String, usize)> = Vec::new();
    for (index, commit) in commits.iter().enumerate() {
        if !order.iter().any(|(hash, _)| hash == &commit.hash) {
            order.push((commit.hash.clone(), index));
        }
    }
    other.sort_by_key(|c| {
        order
            .iter()
            .find(|(hash, _)| hash == &c.hash)
            .map(|(_, idx)| *idx)
            .unwrap_or(0)
    });

    let mut counts: Vec<(String, usize)> = Vec::new();
    let mut names: Vec<(String, String)> = Vec::new();
    for commit in &commits {
        let email_key = commit.author_email.to_lowercase();
        let key = if email_key.is_empty() {
            commit.author_name.to_lowercase()
        } else {
            email_key
        };
        if let Some(slot) = counts.iter_mut().find(|(k, _)| k == &key) {
            slot.1 += 1;
        } else {
            counts.push((key.clone(), 1));
        }
        if !names.iter().any(|(k, _)| k == &key) {
            names.push((key, commit.author_name.clone()));
        }
    }
    let mut contributor_rows: Vec<(String, String, usize)> = counts
        .iter()
        .map(|(key, count)| {
            let name = names
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, n)| n.clone())
                .unwrap_or_default();
            (key.clone(), name, *count)
        })
        .collect();
    contributor_rows.sort_by(|a, b| {
        b.2.cmp(&a.2)
            .then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
    });
    let contributors: Vec<Contributor> = contributor_rows
        .into_iter()
        .map(|(email, name, count)| Contributor {
            name,
            email,
            commits: count,
        })
        .collect();

    Changelog {
        document: params.document,
        repo: params.repo,
        from_ref: params.from_ref,
        from_sha: params.from_sha,
        to_ref: params.to_ref,
        to_sha: params.to_sha,
        version: params.version,
        tag: params.tag,
        date: params.date,
        commits,
        breaking,
        sections,
        other,
        contributors,
        compare_url: params.compare_url,
        repository_url: params.repository_url,
        commit_url_template: params.commit_url_template,
    }
}

/// Normalise a version for display: allow an optional leading `v`.
pub fn display_version(version: Option<&str>) -> Option<String> {
    version.and_then(|v| {
        let trimmed = py_strip(v);
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
}

/// `v1.2.0` -> `1.2.0`; other tag names are kept as-is.
pub fn normalise_tag_version(tag: &str) -> String {
    let chars: Vec<char> = tag.chars().collect();
    if chars.len() > 1 && chars[0] == 'v' && chars[1].is_numeric() {
        chars[1..].iter().collect()
    } else {
        tag.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw_full(subject: &str, body: &str, short: &str, name: &str, email: &str) -> RawCommit {
        RawCommit {
            hash: format!("{}0", short),
            short_hash: short.to_string(),
            author_name: name.to_string(),
            author_email: email.to_string(),
            date: "2026-01-01".to_string(),
            subject: subject.to_string(),
            body: body.to_string(),
        }
    }

    fn raw(subject: &str, body: &str, short: &str) -> RawCommit {
        raw_full(subject, body, short, "Taeyoon Kim", "kim@example.com")
    }

    fn commit(subject: &str, short: &str) -> Commit {
        parse_commit(&raw(subject, "", short))
    }

    fn build(commits: Vec<Commit>, version: Option<&str>, tag: Option<&str>) -> Changelog {
        build_changelog(
            commits,
            BuildChangelogParams {
                document: "changelog".to_string(),
                repo: ".".to_string(),
                from_ref: Some("v0.1.0".to_string()),
                from_sha: Some("1111111".to_string()),
                to_ref: "HEAD".to_string(),
                to_sha: "2222222".to_string(),
                version: version.map(|s| s.to_string()),
                tag: tag.map(|s| s.to_string()),
                date: "2026-01-10".to_string(),
                compare_url: None,
                repository_url: None,
                commit_url_template: None,
            },
        )
    }

    #[test]
    fn parse_conventional_header() {
        let cases = [
            ("feat: add thing", "feat", None, "add thing", false),
            (
                "fix(parser): handle empty body",
                "fix",
                Some("parser"),
                "handle empty body",
                false,
            ),
            (
                "feat(cli)!: rename flag",
                "feat",
                Some("cli"),
                "rename flag",
                true,
            ),
            (
                "docs(readme): Document usage",
                "docs",
                Some("readme"),
                "Document usage",
                false,
            ),
            ("perf: 25% faster", "perf", None, "25% faster", false),
        ];
        for (subject, ctype, scope, desc, bang) in cases {
            let parsed = parse_commit(&raw(subject, "", "abc1234"));
            assert!(parsed.conventional, "{}", subject);
            assert_eq!(parsed.kind.as_deref(), Some(ctype));
            assert_eq!(parsed.scope.as_deref(), scope);
            assert_eq!(parsed.description, desc);
            assert_eq!(parsed.bang, bang);
            assert_eq!(parsed.known_type, STANDARD_TYPES.contains(&ctype));
        }
    }

    #[test]
    fn parse_non_conventional() {
        for subject in [
            "Badly formatted commit message",
            "feat:missing space",
            "feat(api): ",
            "feat(): empty scope",
            "feat(api) : spaced colon",
            ": leading colon",
            "feat(api)(x): double scope",
            "Merge branch 'main' into feature",
        ] {
            let parsed = parse_commit(&raw(subject, "", "abc1234"));
            assert!(!parsed.conventional, "{}", subject);
            assert!(parsed.kind.is_none());
            assert!(parsed.scope.is_none());
            assert_eq!(parsed.description, subject);
            assert!(!parsed.breaking);
            assert_eq!(parsed.section(), OTHER_HEADING);
        }
    }

    #[test]
    fn parse_unknown_type_is_conventional_but_not_known() {
        let parsed = commit("wip(api): draft limiter", "abc1234");
        assert!(parsed.conventional);
        assert_eq!(parsed.kind.as_deref(), Some("wip"));
        assert!(!parsed.known_type);
        assert_eq!(parsed.section(), OTHER_HEADING);
    }

    #[test]
    fn parse_uppercase_type_is_not_known() {
        let parsed = commit("Feat: add thing", "abc1234");
        assert!(parsed.conventional);
        assert!(!parsed.known_type);
    }

    #[test]
    fn parse_bang_makes_breaking_without_note() {
        let parsed = commit("feat(cli)!: rename flag", "abc1234");
        assert!(parsed.breaking);
        assert!(parsed.breaking_note.is_none());
    }

    #[test]
    fn extract_breaking_note_cases() {
        let cases: Vec<(&str, Option<&str>)> = vec![
            (
                "BREAKING CHANGE: use --output instead.",
                Some("use --output instead."),
            ),
            ("BREAKING-CHANGE: hyphen variant", Some("hyphen variant")),
            (
                "some body\n\nBREAKING CHANGE: first line\ncontinued line\n\nmore",
                Some("first line continued line"),
            ),
            ("BREAKING CHANGE: before\nRefs: #12", Some("before")),
            (
                "BREAKING CHANGE: text\nSigned-off-by: Ada <ada@example.com>\nmore",
                Some("text"),
            ),
            ("just a body without footer", None),
            ("", None),
            ("breaking change: lowercase is not a footer", None),
        ];
        for (body, expected) in cases {
            assert_eq!(extract_breaking_note(body).as_deref(), expected, "{}", body);
        }
    }

    #[test]
    fn footer_only_breaking() {
        let parsed = parse_commit(&raw(
            "feat(config): load toml",
            "BREAKING CHANGE: config.yaml is no longer read.",
            "abc1234",
        ));
        assert!(parsed.breaking);
        assert!(!parsed.bang);
        assert_eq!(
            parsed.breaking_note.as_deref(),
            Some("config.yaml is no longer read.")
        );
    }

    #[test]
    fn non_conventional_with_breaking_footer_is_breaking() {
        let parsed = parse_commit(&raw(
            "big rewrite",
            "BREAKING CHANGE: everything moved.",
            "abc1234",
        ));
        assert!(!parsed.conventional);
        assert!(parsed.breaking);
        assert_eq!(parsed.breaking_note.as_deref(), Some("everything moved."));
    }

    #[test]
    fn build_changelog_groups_sections_and_other() {
        let commits = vec![
            commit("chore: bootstrap", "0000001"),
            commit("feat(api): add endpoint", "0000002"),
            commit("feat(core): add model", "0000003"),
            commit("fix: null check", "0000004"),
            commit("fix(api): bad input", "0000005"),
            commit("perf: faster", "0000006"),
            commit("refactor(core): extract", "0000007"),
            commit("docs: readme", "0000008"),
            commit("test: fixtures", "0000009"),
            commit("ci: matrix", "0000010"),
            commit("build: wheel", "0000011"),
            commit("revert: undo", "0000012"),
            commit("wip: unknown type", "0000013"),
            commit("stray message", "0000014"),
        ];
        let changelog = build(commits, Some("1.0.0"), Some("v1.0.0"));
        let headings: Vec<&str> = changelog
            .sections
            .iter()
            .map(|s| s.heading.as_str())
            .collect();
        assert_eq!(
            headings,
            vec![
                "Added",
                "Changed",
                "Performance",
                "Fixed",
                "Documentation",
                "Tests",
                "Build & CI",
                "Chores",
                "Reverted"
            ]
        );
        let added = changelog
            .sections
            .iter()
            .find(|s| s.heading == "Added")
            .unwrap();
        let descriptions: Vec<&str> = added
            .commits
            .iter()
            .map(|c| c.description.as_str())
            .collect();
        assert_eq!(descriptions, vec!["add endpoint", "add model"]);
        let fixed = changelog
            .sections
            .iter()
            .find(|s| s.heading == "Fixed")
            .unwrap();
        let descriptions: Vec<&str> = fixed
            .commits
            .iter()
            .map(|c| c.description.as_str())
            .collect();
        assert_eq!(descriptions, vec!["null check", "bad input"]);
        let subjects: Vec<&str> = changelog.other.iter().map(|c| c.subject.as_str()).collect();
        assert_eq!(subjects, vec!["wip: unknown type", "stray message"]);
    }

    #[test]
    fn build_changelog_breaking_is_separated_from_sections() {
        let commits = vec![
            parse_commit(&raw(
                "feat(cli)!: rename flag",
                "BREAKING CHANGE: use --output.",
                "0000001",
            )),
            commit("feat(api): add endpoint", "0000002"),
        ];
        let changelog = build(commits, Some("1.0.0"), Some("v1.0.0"));
        let breaking: Vec<&str> = changelog
            .breaking
            .iter()
            .map(|c| c.description.as_str())
            .collect();
        assert_eq!(breaking, vec!["rename flag"]);
        let added = changelog
            .sections
            .iter()
            .find(|s| s.heading == "Added")
            .unwrap();
        let descriptions: Vec<&str> = added
            .commits
            .iter()
            .map(|c| c.description.as_str())
            .collect();
        assert_eq!(descriptions, vec!["add endpoint"]);
    }

    #[test]
    fn build_changelog_contributors_dedupe_and_sort() {
        let commits = vec![
            parse_commit(&raw_full(
                "feat: a",
                "",
                "0000001",
                "Taeyoon Kim",
                "kim@example.com",
            )),
            parse_commit(&raw_full(
                "feat: b",
                "",
                "0000002",
                "Ada Lovelace",
                "ada@example.com",
            )),
            parse_commit(&raw_full(
                "feat: c",
                "",
                "0000003",
                "Taeyoon Kim",
                "KIM@example.com",
            )),
            parse_commit(&raw_full(
                "feat: d",
                "",
                "0000004",
                "Ada Lovelace",
                "ada@example.com",
            )),
            parse_commit(&raw_full(
                "feat: e",
                "",
                "0000005",
                "Grace Hopper",
                "grace@example.com",
            )),
        ];
        let changelog = build(commits, Some("1.0.0"), Some("v1.0.0"));
        let rows: Vec<(&str, usize)> = changelog
            .contributors
            .iter()
            .map(|c| (c.name.as_str(), c.commits))
            .collect();
        assert_eq!(
            rows,
            vec![("Ada Lovelace", 2), ("Taeyoon Kim", 2), ("Grace Hopper", 1)]
        );
        let kim = changelog
            .contributors
            .iter()
            .find(|c| c.name == "Taeyoon Kim")
            .unwrap();
        assert_eq!(kim.email, "kim@example.com");
    }

    #[test]
    fn build_changelog_summary() {
        let commits = vec![
            commit("feat: a", "0000001"),
            parse_commit(&raw("feat(cli)!: b", "BREAKING CHANGE: x", "0000002")),
            commit("fix: c", "0000003"),
            commit("stray message", "0000004"),
        ];
        let summary = build(commits, Some("1.0.0"), Some("v1.0.0")).summary();
        assert_eq!(summary.commits, 4);
        assert_eq!(summary.conventional, 3);
        assert_eq!(summary.non_conventional, 1);
        assert_eq!(summary.breaking, 1);
        assert_eq!(summary.contributors, 1);
        let by_type: Vec<(&str, usize)> = summary
            .by_type
            .iter()
            .map(|(k, v)| (k.as_str(), *v))
            .collect();
        assert_eq!(by_type, vec![("feat", 2), ("fix", 1)]);
    }

    #[test]
    fn build_changelog_empty() {
        let changelog = build(vec![], Some("1.0.0"), Some("v1.0.0"));
        assert!(changelog.commits.is_empty());
        assert!(changelog.breaking.is_empty());
        assert!(changelog.sections.is_empty());
        assert!(changelog.other.is_empty());
        assert!(changelog.contributors.is_empty());
        assert_eq!(changelog.summary().commits, 0);
    }

    #[test]
    fn title_unreleased_without_version() {
        assert_eq!(build(vec![], None, None).title(), "Unreleased");
        assert_eq!(
            build(vec![], Some("1.0.0"), Some("v1.0.0")).title(),
            "1.0.0"
        );
    }

    #[test]
    fn display_version_and_normalise_tag() {
        assert_eq!(display_version(Some("1.2.0")).as_deref(), Some("1.2.0"));
        assert_eq!(display_version(Some("v1.2.0")).as_deref(), Some("v1.2.0"));
        assert_eq!(display_version(Some("  ")), None);
        assert_eq!(display_version(None), None);
        assert_eq!(normalise_tag_version("v1.2.0"), "1.2.0");
        assert_eq!(normalise_tag_version("1.2.0"), "1.2.0");
        assert_eq!(normalise_tag_version("release-2026"), "release-2026");
        assert_eq!(normalise_tag_version("vnext"), "vnext");
    }

    #[test]
    fn commit_section_property_for_known_types() {
        assert_eq!(commit("fix: x", "abc1234").section(), "Fixed");
        assert_eq!(commit("style: x", "abc1234").section(), "Changed");
        assert_eq!(commit("build: x", "abc1234").section(), "Build & CI");
    }
}
