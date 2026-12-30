//! Renderers for CHANGELOG drafts, GitHub release notes, plain text and JSON.

use crate::commits::{Changelog, Commit, OTHER_HEADING};
use crate::json::{dump_pretty, JsonValue};
use crate::VERSION;

pub fn section_emoji(heading: &str) -> &'static str {
    match heading {
        "Added" => "✨",
        "Changed" => "♻️",
        "Performance" => "⚡",
        "Fixed" => "🐛",
        "Documentation" => "📝",
        "Tests" => "✅",
        "Build & CI" => "🔧",
        "Chores" => "🧹",
        "Reverted" => "⏪",
        "Other Changes" => "📦",
        _ => "•",
    }
}

/// `1 commit` / `2 commits`.
pub fn plural(count: usize, singular: &str) -> String {
    let word = if count == 1 {
        singular.to_string()
    } else {
        format!("{}s", singular)
    };
    format!("{} {}", count, word)
}

pub fn summary_line(cl: &Changelog) -> String {
    let summary = cl.summary();
    [
        plural(summary.commits, "commit"),
        plural(summary.contributors, "contributor"),
        plural(summary.breaking, "breaking change"),
    ]
    .join(" · ")
}

fn commit_ref(commit: &Commit, cl: &Changelog) -> String {
    match cl.commit_url(commit) {
        Some(url) => format!("[`{}`]({})", commit.short_hash, url),
        None => format!("`{}`", commit.short_hash),
    }
}

fn commit_body(commit: &Commit, cl: &Changelog, include_note: bool) -> String {
    let prefix = match &commit.scope {
        Some(scope) => format!("**{}**: ", scope),
        None => String::new(),
    };
    let mut line = format!(
        "{}{} ({})",
        prefix,
        commit.description,
        commit_ref(commit, cl)
    );
    if include_note {
        if let Some(note) = &commit.breaking_note {
            line.push_str(&format!(" — {}", note));
        }
    }
    line
}

/// Consecutive grouping by scope (scope-less commits use "general").
fn group_by_scope(commits: &[Commit]) -> Vec<(String, Vec<&Commit>)> {
    let mut groups: Vec<(String, Vec<&Commit>)> = Vec::new();
    for commit in commits {
        let scope = commit
            .scope
            .clone()
            .unwrap_or_else(|| "general".to_string());
        if let Some(last) = groups.last_mut() {
            if last.0 == scope {
                last.1.push(commit);
                continue;
            }
        }
        groups.push((scope, vec![commit]));
    }
    groups
}

fn render_section_markdown(
    commits: &[Commit],
    cl: &Changelog,
    group_by: &str,
    include_note: bool,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if group_by == "scope" {
        for (scope, members) in group_by_scope(commits) {
            lines.push(format!("#### {}", scope));
            lines.push(String::new());
            for commit in members {
                lines.push(format!("- {}", commit_body(commit, cl, include_note)));
            }
            lines.push(String::new());
        }
    } else {
        for commit in commits {
            lines.push(format!("- {}", commit_body(commit, cl, include_note)));
        }
        lines.push(String::new());
    }
    lines
}

fn range_text(cl: &Changelog) -> String {
    let start = cl
        .from_ref
        .clone()
        .unwrap_or_else(|| "beginning".to_string());
    format!("{} → {}", start, cl.to_ref)
}

fn finish(lines: Vec<String>) -> String {
    let mut text = lines.join("\n");
    while text.ends_with('\n') {
        text.pop();
    }
    text.push('\n');
    text
}

/// Keep a Changelog style draft (`# Changelog` + `## [version] - date`).
pub fn render_changelog_markdown(cl: &Changelog, group_by: &str) -> String {
    let mut lines: Vec<String> = vec!["# Changelog".to_string(), String::new()];
    if let Some(version) = &cl.version {
        lines.push(format!("## [{}] - {}", version, cl.date));
    } else {
        lines.push("## [Unreleased]".to_string());
    }
    lines.push(String::new());

    if cl.commits.is_empty() {
        lines.push("_No commits in range._".to_string());
        lines.push(String::new());
    } else {
        if !cl.breaking.is_empty() {
            lines.push("### ⚠ BREAKING CHANGES".to_string());
            lines.push(String::new());
            lines.extend(render_section_markdown(&cl.breaking, cl, "type", true));
        }
        for section in &cl.sections {
            lines.push(format!("### {}", section.heading));
            lines.push(String::new());
            lines.extend(render_section_markdown(
                &section.commits,
                cl,
                group_by,
                false,
            ));
        }
        if !cl.other.is_empty() {
            lines.push("### Other Changes".to_string());
            lines.push(String::new());
            lines.extend(render_section_markdown(&cl.other, cl, "type", false));
        }

        lines.push("### Contributors".to_string());
        lines.push(String::new());
        for contributor in &cl.contributors {
            lines.push(format!("- {}", contributor.name));
        }
        lines.push(String::new());
        lines.push(format!("**{}**", summary_line(cl)));
        lines.push(String::new());
    }

    if cl.compare_url.is_some() && cl.from_ref.is_some() {
        lines.push(format!(
            "[{}]: {}",
            cl.title(),
            cl.compare_url.as_deref().unwrap_or("")
        ));
        lines.push(String::new());
    }
    finish(lines)
}

/// GitHub release notes style Markdown.
pub fn render_release_notes_markdown(cl: &Changelog, group_by: &str) -> String {
    let heading = match &cl.version {
        Some(version) => {
            let label = if version.to_lowercase().starts_with('v') {
                version.clone()
            } else {
                format!("v{}", version)
            };
            format!("## {} — {}", label, cl.date)
        }
        None => "## Unreleased".to_string(),
    };
    let mut lines: Vec<String> = vec![heading, String::new()];
    lines.push(format!(
        "**{}** · range `{}`...`{}`",
        summary_line(cl),
        cl.from_ref.as_deref().unwrap_or("beginning"),
        cl.to_ref
    ));
    lines.push(String::new());

    if cl.commits.is_empty() {
        lines.push("_No commits in range._".to_string());
        lines.push(String::new());
    } else {
        if !cl.breaking.is_empty() {
            lines.push("### ⚠️ Breaking Changes".to_string());
            lines.push(String::new());
            lines.extend(render_section_markdown(&cl.breaking, cl, "type", true));
        }
        for section in &cl.sections {
            lines.push(format!(
                "### {} {}",
                section_emoji(&section.heading),
                section.heading
            ));
            lines.push(String::new());
            lines.extend(render_section_markdown(
                &section.commits,
                cl,
                group_by,
                false,
            ));
        }
        if !cl.other.is_empty() {
            lines.push(format!(
                "### {} Other Changes",
                section_emoji(OTHER_HEADING)
            ));
            lines.push(String::new());
            lines.extend(render_section_markdown(&cl.other, cl, "type", false));
        }
    }

    if cl.compare_url.is_some() && cl.from_ref.is_some() {
        lines.push(format!(
            "**Full Changelog**: {}",
            cl.compare_url.as_deref().unwrap_or("")
        ));
    } else {
        lines.push(format!(
            "**Range**: `{}`...`{}`",
            cl.from_ref.as_deref().unwrap_or("beginning"),
            cl.to_ref
        ));
    }
    finish(lines)
}

fn text_item(commit: &Commit, include_note: bool) -> String {
    let prefix = match &commit.scope {
        Some(scope) => format!("{}: ", scope),
        None => String::new(),
    };
    let mut text = format!(
        "  - {}{} ({})",
        prefix, commit.description, commit.short_hash
    );
    if include_note {
        if let Some(note) = &commit.breaking_note {
            text.push_str(&format!(" — {}", note));
        }
    }
    text
}

/// Plain-text outline.
pub fn render_text(cl: &Changelog) -> String {
    let title = match &cl.version {
        Some(version) => format!("Release {} ({})", version, cl.date),
        None => "Unreleased".to_string(),
    };
    let mut lines: Vec<String> = vec![
        title,
        format!("Range: {} ({})", range_text(cl), summary_line(cl)),
        String::new(),
    ];
    if cl.commits.is_empty() {
        lines.push("No commits in range.".to_string());
        return lines.join("\n") + "\n";
    }

    if !cl.breaking.is_empty() {
        lines.push("BREAKING CHANGES".to_string());
        for commit in &cl.breaking {
            lines.push(text_item(commit, true));
        }
        lines.push(String::new());
    }
    for section in &cl.sections {
        lines.push(section.heading.to_uppercase());
        for commit in &section.commits {
            lines.push(text_item(commit, false));
        }
        lines.push(String::new());
    }
    if !cl.other.is_empty() {
        lines.push(OTHER_HEADING.to_uppercase());
        for commit in &cl.other {
            lines.push(text_item(commit, false));
        }
        lines.push(String::new());
    }
    lines.push("CONTRIBUTORS".to_string());
    for contributor in &cl.contributors {
        lines.push(format!(
            "  - {} ({})",
            contributor.name,
            plural(contributor.commits, "commit")
        ));
    }
    finish(lines)
}

fn commit_to_json(commit: &Commit) -> JsonValue {
    JsonValue::obj(vec![
        ("hash", JsonValue::str(commit.hash.clone())),
        ("short_hash", JsonValue::str(commit.short_hash.clone())),
        ("type", JsonValue::opt_string(commit.kind.as_ref())),
        ("scope", JsonValue::opt_string(commit.scope.as_ref())),
        ("breaking", JsonValue::Bool(commit.breaking)),
        (
            "breaking_note",
            JsonValue::opt_string(commit.breaking_note.as_ref()),
        ),
        ("description", JsonValue::str(commit.description.clone())),
        ("subject", JsonValue::str(commit.subject.clone())),
        (
            "author",
            JsonValue::obj(vec![
                ("name", JsonValue::str(commit.author_name.clone())),
                ("email", JsonValue::str(commit.author_email.clone())),
            ]),
        ),
        ("date", JsonValue::str(commit.date.clone())),
    ])
}

fn summary_to_json(cl: &Changelog) -> JsonValue {
    let summary = cl.summary();
    let by_type = JsonValue::Object(
        summary
            .by_type
            .iter()
            .map(|(k, v)| (k.clone(), JsonValue::Int(*v as i64)))
            .collect(),
    );
    JsonValue::obj(vec![
        ("commits", JsonValue::Int(summary.commits as i64)),
        ("conventional", JsonValue::Int(summary.conventional as i64)),
        (
            "non_conventional",
            JsonValue::Int(summary.non_conventional as i64),
        ),
        ("breaking", JsonValue::Int(summary.breaking as i64)),
        ("contributors", JsonValue::Int(summary.contributors as i64)),
        ("by_type", by_type),
    ])
}

pub fn render_json(cl: &Changelog) -> String {
    let sections: Vec<JsonValue> = cl
        .sections
        .iter()
        .map(|section| {
            JsonValue::obj(vec![
                ("heading", JsonValue::str(section.heading.clone())),
                (
                    "types",
                    JsonValue::arr(section.types.iter().map(|t| JsonValue::str(*t)).collect()),
                ),
                (
                    "commits",
                    JsonValue::arr(section.commits.iter().map(commit_to_json).collect()),
                ),
            ])
        })
        .collect();
    let contributors: Vec<JsonValue> = cl
        .contributors
        .iter()
        .map(|c| {
            JsonValue::obj(vec![
                ("name", JsonValue::str(c.name.clone())),
                ("email", JsonValue::str(c.email.clone())),
                ("commits", JsonValue::Int(c.commits as i64)),
            ])
        })
        .collect();
    let data = JsonValue::obj(vec![
        ("tool", JsonValue::str("changelog-from-git")),
        ("version", JsonValue::str(VERSION)),
        ("document", JsonValue::str(cl.document.clone())),
        ("repo", JsonValue::str(cl.repo.clone())),
        (
            "range",
            JsonValue::obj(vec![
                ("from", JsonValue::opt_string(cl.from_ref.as_ref())),
                ("from_sha", JsonValue::opt_string(cl.from_sha.as_ref())),
                ("to", JsonValue::str(cl.to_ref.clone())),
                ("to_sha", JsonValue::str(cl.to_sha.clone())),
            ]),
        ),
        (
            "release",
            JsonValue::obj(vec![
                ("version", JsonValue::opt_string(cl.version.as_ref())),
                ("tag", JsonValue::opt_string(cl.tag.as_ref())),
                ("title", JsonValue::str(cl.title())),
                ("date", JsonValue::str(cl.date.clone())),
            ]),
        ),
        ("summary", summary_to_json(cl)),
        (
            "breaking",
            JsonValue::arr(cl.breaking.iter().map(commit_to_json).collect()),
        ),
        ("sections", JsonValue::arr(sections)),
        (
            "other",
            JsonValue::arr(cl.other.iter().map(commit_to_json).collect()),
        ),
        ("contributors", JsonValue::arr(contributors)),
        (
            "links",
            JsonValue::obj(vec![
                (
                    "repository",
                    JsonValue::opt_string(cl.repository_url.as_ref()),
                ),
                ("compare", JsonValue::opt_string(cl.compare_url.as_ref())),
            ]),
        ),
    ]);
    dump_pretty(&data) + "\n"
}

/// Render `cl` as markdown (changelog or release notes), text or json.
pub fn render_document(cl: &Changelog, fmt: &str, group_by: &str) -> Result<String, String> {
    match fmt {
        "json" => Ok(render_json(cl)),
        "text" => Ok(render_text(cl)),
        "markdown" => {
            if cl.document == "release-notes" {
                Ok(render_release_notes_markdown(cl, group_by))
            } else {
                Ok(render_changelog_markdown(cl, group_by))
            }
        }
        other => Err(format!("unknown format: {}", other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commits::{build_changelog, parse_commit, BuildChangelogParams};
    use crate::gitio::RawCommit;

    fn make(subject: &str, short: &str, body: &str) -> Commit {
        parse_commit(&RawCommit {
            hash: format!("{}{}", short, "0".repeat(33)),
            short_hash: short.to_string(),
            author_name: "Taeyoon Kim".to_string(),
            author_email: "kim@example.com".to_string(),
            date: "2026-01-05".to_string(),
            subject: subject.to_string(),
            body: body.to_string(),
        })
    }

    fn sample_changelog(document: &str, version: Option<&str>, tag: Option<&str>) -> Changelog {
        let commits = vec![
            make("feat(api): add endpoint", "1111111", ""),
            make(
                "feat(cli)!: rename --out to --output",
                "2222222",
                "BREAKING CHANGE: use --output instead.",
            ),
            make("fix: null check", "3333333", ""),
            make("docs(readme): document exit codes", "4444444", ""),
            make("stray message", "5555555", ""),
        ];
        build_changelog(
            commits,
            BuildChangelogParams {
                document: document.to_string(),
                repo: ".".to_string(),
                from_ref: Some("v0.9.0".to_string()),
                from_sha: Some("0000001".to_string()),
                to_ref: "HEAD".to_string(),
                to_sha: "9999999".to_string(),
                version: version.map(|s| s.to_string()),
                tag: tag.map(|s| s.to_string()),
                date: "2026-01-10".to_string(),
                compare_url: None,
                repository_url: None,
                commit_url_template: None,
            },
        )
    }

    fn empty_changelog() -> Changelog {
        build_changelog(
            vec![],
            BuildChangelogParams {
                document: "changelog".to_string(),
                repo: ".".to_string(),
                from_ref: None,
                from_sha: None,
                to_ref: "HEAD".to_string(),
                to_sha: "9999999".to_string(),
                version: None,
                tag: None,
                date: "2026-01-10".to_string(),
                compare_url: None,
                repository_url: None,
                commit_url_template: None,
            },
        )
    }

    #[test]
    fn plural_words() {
        assert_eq!(plural(1, "commit"), "1 commit");
        assert_eq!(plural(2, "commit"), "2 commits");
        assert_eq!(plural(0, "breaking change"), "0 breaking changes");
    }

    #[test]
    fn summary_line_text() {
        assert_eq!(
            summary_line(&sample_changelog(
                "changelog",
                Some("1.0.0"),
                Some("v1.0.0")
            )),
            "5 commits · 1 contributor · 1 breaking change"
        );
    }

    #[test]
    fn changelog_markdown_structure() {
        let cl = sample_changelog("changelog", Some("1.0.0"), Some("v1.0.0"));
        let text = render_changelog_markdown(&cl, "type");
        assert!(text.starts_with("# Changelog\n\n## [1.0.0] - 2026-01-10\n"));
        assert!(text.contains("### ⚠ BREAKING CHANGES"));
        assert!(text
            .contains("- **cli**: rename --out to --output (`2222222`) — use --output instead."));
        assert!(text.contains("### Added\n\n- **api**: add endpoint (`1111111`)"));
        assert!(text.contains("### Fixed\n\n- null check (`3333333`)"));
        assert!(text.contains("### Documentation\n\n- **readme**: document exit codes (`4444444`)"));
        assert!(text.contains("### Other Changes\n\n- stray message (`5555555`)"));
        assert!(text.contains("### Contributors\n\n- Taeyoon Kim\n"));
        assert!(text
            .trim_end()
            .ends_with("**5 commits · 1 contributor · 1 breaking change**"));
        let added_block = text
            .split("### Added")
            .nth(1)
            .unwrap()
            .split("###")
            .next()
            .unwrap();
        assert!(!added_block.contains("rename --out"));
        assert!(
            text.find("BREAKING CHANGES").unwrap() < text.find("### Added").unwrap()
                && text.find("### Added").unwrap() < text.find("### Fixed").unwrap()
                && text.find("### Fixed").unwrap() < text.find("### Documentation").unwrap()
        );
    }

    #[test]
    fn changelog_markdown_unreleased_heading() {
        let cl = sample_changelog("changelog", None, None);
        let text = render_changelog_markdown(&cl, "type");
        assert!(text.contains("## [Unreleased]\n"));
        assert!(!text.split("###").next().unwrap().contains("2026-01-10"));
    }

    #[test]
    fn changelog_markdown_empty_range() {
        let text = render_changelog_markdown(&empty_changelog(), "type");
        assert!(text.contains("_No commits in range._"));
        assert!(!text.contains("### Added"));
    }

    #[test]
    fn changelog_markdown_group_by_scope() {
        let cl = sample_changelog("changelog", Some("1.0.0"), Some("v1.0.0"));
        let text = render_changelog_markdown(&cl, "scope");
        let added_block = text
            .split("### Added")
            .nth(1)
            .unwrap()
            .split("### Fixed")
            .next()
            .unwrap();
        assert!(added_block.contains("#### api\n\n- **api**: add endpoint"));
        let fixed_block = text
            .split("### Fixed")
            .nth(1)
            .unwrap()
            .split("\n### ")
            .next()
            .unwrap();
        assert!(fixed_block.contains("#### general\n\n- null check"));
    }

    #[test]
    fn changelog_markdown_with_links() {
        let mut cl = sample_changelog("changelog", Some("1.0.0"), Some("v1.0.0"));
        cl.compare_url = Some("https://github.com/o/r/compare/v0.9.0...HEAD".to_string());
        cl.repository_url = Some("https://github.com/o/r".to_string());
        cl.commit_url_template = Some("https://github.com/o/r/commit/{sha}".to_string());
        let text = render_changelog_markdown(&cl, "type");
        let expected = format!(
            "- **api**: add endpoint ([`1111111`](https://github.com/o/r/commit/1111111{}))",
            "0".repeat(33)
        );
        assert!(text.contains(&expected));
        assert!(text.contains("[1.0.0]: https://github.com/o/r/compare/v0.9.0...HEAD"));
    }

    #[test]
    fn release_notes_markdown_structure() {
        let cl = sample_changelog("release-notes", Some("1.0.0"), Some("v1.0.0"));
        let text = render_release_notes_markdown(&cl, "type");
        assert!(text.starts_with("## v1.0.0 — 2026-01-10\n"));
        assert!(text.contains(
            "**5 commits · 1 contributor · 1 breaking change** · range `v0.9.0`...`HEAD`"
        ));
        assert!(text.contains("### ⚠️ Breaking Changes"));
        assert!(text.contains("### ✨ Added"));
        assert!(text.contains("### 🐛 Fixed"));
        assert!(text.contains("### 📝 Documentation"));
        assert!(text.contains("### 📦 Other Changes"));
        assert!(text.trim_end().ends_with("**Range**: `v0.9.0`...`HEAD`"));
    }

    #[test]
    fn release_notes_with_compare_link() {
        let mut cl = sample_changelog("release-notes", Some("1.0.0"), Some("v1.0.0"));
        cl.compare_url = Some("https://github.com/o/r/compare/v0.9.0...HEAD".to_string());
        let text = render_release_notes_markdown(&cl, "type");
        assert!(text
            .trim_end()
            .ends_with("**Full Changelog**: https://github.com/o/r/compare/v0.9.0...HEAD"));
        assert!(!text.contains("**Range**"));
    }

    #[test]
    fn release_notes_without_from_ref_uses_beginning() {
        let mut cl = sample_changelog("release-notes", Some("1.0.0"), Some("v1.0.0"));
        cl.from_ref = None;
        let text = render_release_notes_markdown(&cl, "type");
        assert!(text.contains("range `beginning`...`HEAD`"));
        assert!(text.contains("**Range**: `beginning`...`HEAD`"));
    }

    #[test]
    fn text_render_outline() {
        let cl = sample_changelog("changelog", Some("1.0.0"), Some("v1.0.0"));
        let text = render_text(&cl);
        assert!(text.starts_with("Release 1.0.0 (2026-01-10)\n"));
        assert!(
            text.contains("Range: v0.9.0 → HEAD (5 commits · 1 contributor · 1 breaking change)")
        );
        assert!(text.contains(
            "BREAKING CHANGES\n  - cli: rename --out to --output (2222222) — use --output instead."
        ));
        assert!(text.contains("ADDED\n  - api: add endpoint (1111111)"));
        assert!(text.contains("OTHER CHANGES\n  - stray message (5555555)"));
        assert!(text.contains("CONTRIBUTORS\n  - Taeyoon Kim (5 commits)"));
    }

    #[test]
    fn text_render_unreleased_and_empty() {
        let text = render_text(&empty_changelog());
        assert!(text.starts_with("Unreleased\n"));
        assert!(text.contains("No commits in range."));
    }

    #[test]
    fn json_render_structure() {
        let mut cl = sample_changelog("changelog", Some("1.0.0"), Some("v1.0.0"));
        cl.compare_url = Some("https://github.com/o/r/compare/v0.9.0...HEAD".to_string());
        cl.repository_url = Some("https://github.com/o/r".to_string());
        let text = render_json(&cl);
        assert!(text.contains("\"tool\": \"changelog-from-git\""));
        assert!(text.contains("\"document\": \"changelog\""));
        assert!(text.contains("\"repo\": \".\""));
        assert!(text.contains("\"from\": \"v0.9.0\""));
        assert!(text.contains("\"from_sha\": \"0000001\""));
        assert!(text.contains("\"to\": \"HEAD\""));
        assert!(text.contains("\"to_sha\": \"9999999\""));
        assert!(text.contains("\"version\": \"1.0.0\""));
        assert!(text.contains("\"tag\": \"v1.0.0\""));
        assert!(text.contains("\"title\": \"1.0.0\""));
        assert!(text.contains("\"date\": \"2026-01-10\""));
        assert!(text.contains("\"commits\": 5"));
        assert!(text.contains("\"breaking\": 1"));
        assert!(text.contains("\"description\": \"rename --out to --output\""));
        assert!(text.contains("\"breaking_note\": \"use --output instead.\""));
        assert!(text.contains("\"heading\": \"Added\""));
        assert!(text.contains("\"heading\": \"Fixed\""));
        assert!(text.contains("\"heading\": \"Documentation\""));
        assert!(text.contains("\"type\": \"feat\""));
        assert!(text.contains("\"subject\": \"stray message\""));
        assert!(text.contains("\"name\": \"Taeyoon Kim\""));
        assert!(text.contains("\"email\": \"kim@example.com\""));
        assert!(text.contains("\"repository\": \"https://github.com/o/r\""));
        assert!(text.contains("\"compare\": \"https://github.com/o/r/compare/v0.9.0...HEAD\""));
        assert!(text.ends_with("\n"));
    }

    #[test]
    fn render_document_dispatches() {
        let cl = sample_changelog("changelog", Some("1.0.0"), Some("v1.0.0"));
        assert_eq!(
            render_document(&cl, "markdown", "type").unwrap(),
            render_changelog_markdown(&cl, "type")
        );
        assert_eq!(
            render_document(&cl, "text", "type").unwrap(),
            render_text(&cl)
        );
        assert_eq!(
            render_document(&cl, "json", "type").unwrap(),
            render_json(&cl)
        );
        let notes = sample_changelog("release-notes", Some("1.0.0"), Some("v1.0.0"));
        assert_eq!(
            render_document(&notes, "markdown", "type").unwrap(),
            render_release_notes_markdown(&notes, "type")
        );
        assert!(render_document(&cl, "yaml", "type").is_err());
    }

    #[test]
    fn release_notes_json_keeps_document_kind() {
        let notes = sample_changelog("release-notes", Some("1.0.0"), Some("v1.0.0"));
        let text = render_document(&notes, "json", "type").unwrap();
        assert!(text.contains("\"document\": \"release-notes\""));
    }
}
