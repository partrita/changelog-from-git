//! Command-line interface for changelog-from-git (argparse-compatible behaviour:
//! same options, help texts, error messages and exit codes as v0.1.0).
//! Deliberate difference: long options must be spelled out in full (argparse's
//! unambiguous-prefix abbreviation is not supported).

use std::io::Write;
use std::path::Path;

use crate::commits::{
    build_changelog, display_version, normalise_tag_version, parse_commit, BuildChangelogParams,
    Changelog,
};
use crate::errors::ChangelogError;
use crate::gitio::{
    commit_date, ensure_repo, github_link, list_commits, previous_tag, resolve_ref, tags_at,
};
use crate::helptext::{
    GENERATE_HELP, GENERATE_USAGE, LINT_HELP, LINT_USAGE, RELEASE_NOTES_HELP, RELEASE_NOTES_USAGE,
    TOP_HELP, TOP_USAGE, VERSION_HELP, VERSION_USAGE,
};
use crate::lint::{lint_commits, parse_allowed_types, render_lint};
use crate::pytext::{normalize_path_str, py_repr_str, strerror_only};
use crate::render::render_document;
use crate::VERSION;

pub const PROG: &str = "changelog-from-git";
const EXIT_ERROR: i32 = 2;

const DOCUMENT_FORMATS: [&str; 3] = ["markdown", "json", "text"];
const LINT_FORMATS: [&str; 2] = ["text", "json"];
const GROUP_BY: [&str; 2] = ["type", "scope"];

struct CliError {
    usage: &'static str,
    prog: &'static str,
    msg: String,
}

fn write_stdout(text: &str) {
    let mut out = std::io::stdout();
    let _ = out.write_all(text.as_bytes());
    let _ = out.flush();
}

fn write_stderr(text: &str) {
    let mut err = std::io::stderr();
    let _ = err.write_all(text.as_bytes());
    let _ = err.flush();
}

fn emit_error(err: &CliError) -> i32 {
    write_stderr(&format!("{}{}: error: {}\n", err.usage, err.prog, err.msg));
    EXIT_ERROR
}

fn is_negative_number(tok: &str) -> bool {
    let Some(body) = tok.strip_prefix('-') else {
        return false;
    };
    if body.is_empty() {
        return false;
    }
    if body.bytes().all(|b| b.is_ascii_digit()) {
        return true;
    }
    if let Some((int_part, frac)) = body.split_once('.') {
        return !int_part.is_empty()
            && int_part.bytes().all(|b| b.is_ascii_digit())
            && !frac.is_empty()
            && frac.bytes().all(|b| b.is_ascii_digit());
    }
    false
}

fn looks_like_option(tok: &str) -> bool {
    tok.starts_with('-') && tok != "-" && !is_negative_number(tok)
}

fn split_inline(tok: &str) -> (&str, Option<&str>) {
    if tok.starts_with("--") {
        if let Some((name, value)) = tok.split_once('=') {
            return (name, Some(value));
        }
    }
    (tok, None)
}

fn option_value(
    argv: &[String],
    i: &mut usize,
    display: &str,
    inline: Option<&str>,
    usage: &'static str,
    prog: &'static str,
) -> Result<String, CliError> {
    if let Some(value) = inline {
        *i += 1;
        return Ok(value.to_string());
    }
    if let Some(next) = argv.get(*i + 1) {
        if !looks_like_option(next) {
            *i += 2;
            return Ok(next.clone());
        }
    }
    Err(CliError {
        usage,
        prog,
        msg: format!("argument {}: expected one argument", display),
    })
}

fn parse_choice(
    value: &str,
    choices: &[&str],
    display: &str,
    usage: &'static str,
    prog: &'static str,
) -> Result<String, CliError> {
    if choices.contains(&value) {
        Ok(value.to_string())
    } else {
        Err(CliError {
            usage,
            prog,
            msg: format!(
                "argument {}: invalid choice: {} (choose from {})",
                display,
                py_repr_str(value),
                choices.join(", ")
            ),
        })
    }
}

// --------------------------------------------------------------------------- option structs

struct DocumentOpts {
    repo_path: String,
    from_ref: Option<String>,
    to: String,
    version: Option<String>,
    format: String,
    group_by: String,
    output: Option<String>,
}

struct LintOpts {
    repo_path: String,
    from_ref: Option<String>,
    to: String,
    format: String,
    types: Option<String>,
    output: Option<String>,
}

enum Action {
    Help(&'static str),
    Generate(DocumentOpts),
    ReleaseNotes(DocumentOpts),
    Lint(LintOpts),
    Version,
}

// --------------------------------------------------------------------------- sub parsers

fn parse_document(
    argv: &[String],
    extras: &mut Vec<String>,
    sub: &'static str,
    help: &'static str,
    usage: &'static str,
) -> Result<Action, CliError> {
    let prog: &'static str = match sub {
        "generate" => "changelog-from-git generate",
        _ => "changelog-from-git release-notes",
    };
    let mut repo_path: Option<String> = None;
    let mut from_ref: Option<String> = None;
    let mut to = "HEAD".to_string();
    let mut version: Option<String> = None;
    let mut format = "markdown".to_string();
    let mut group_by = "type".to_string();
    let mut output: Option<String> = None;

    let mut i = 0usize;
    while i < argv.len() {
        let tok = &argv[i];
        if tok == "-h" || tok == "--help" {
            return Ok(Action::Help(help));
        }
        if tok == "--" {
            for rest in &argv[i + 1..] {
                if repo_path.is_none() {
                    repo_path = Some(rest.clone());
                } else {
                    extras.push(rest.clone());
                }
            }
            break;
        }
        let (name, inline) = split_inline(tok);
        match name {
            "--from" => {
                from_ref = Some(option_value(argv, &mut i, "--from", inline, usage, prog)?);
            }
            "--to" => {
                to = option_value(argv, &mut i, "--to", inline, usage, prog)?;
            }
            "--version" => {
                version = Some(option_value(
                    argv,
                    &mut i,
                    "--version",
                    inline,
                    usage,
                    prog,
                )?);
            }
            "--format" => {
                let value = option_value(argv, &mut i, "--format", inline, usage, prog)?;
                format = parse_choice(&value, &DOCUMENT_FORMATS, "--format", usage, prog)?;
            }
            "--group-by" => {
                let value = option_value(argv, &mut i, "--group-by", inline, usage, prog)?;
                group_by = parse_choice(&value, &GROUP_BY, "--group-by", usage, prog)?;
            }
            "--output" => {
                output = Some(option_value(argv, &mut i, "--output", inline, usage, prog)?);
            }
            _ => {
                if !looks_like_option(tok) && repo_path.is_none() {
                    repo_path = Some(tok.clone());
                    i += 1;
                    continue;
                }
                extras.push(tok.clone());
                i += 1;
            }
        }
    }
    let opts = DocumentOpts {
        repo_path: repo_path.unwrap_or_else(|| ".".to_string()),
        from_ref,
        to,
        version,
        format,
        group_by,
        output,
    };
    match sub {
        "generate" => Ok(Action::Generate(opts)),
        _ => Ok(Action::ReleaseNotes(opts)),
    }
}

fn parse_lint(argv: &[String], extras: &mut Vec<String>) -> Result<Action, CliError> {
    const PROG: &str = "changelog-from-git lint";
    const USAGE: &str = LINT_USAGE;
    let mut repo_path: Option<String> = None;
    let mut from_ref: Option<String> = None;
    let mut to = "HEAD".to_string();
    let mut format = "text".to_string();
    let mut types: Option<String> = None;
    let mut output: Option<String> = None;

    let mut i = 0usize;
    while i < argv.len() {
        let tok = &argv[i];
        if tok == "-h" || tok == "--help" {
            return Ok(Action::Help(LINT_HELP));
        }
        if tok == "--" {
            for rest in &argv[i + 1..] {
                if repo_path.is_none() {
                    repo_path = Some(rest.clone());
                } else {
                    extras.push(rest.clone());
                }
            }
            break;
        }
        let (name, inline) = split_inline(tok);
        match name {
            "--from" => {
                from_ref = Some(option_value(argv, &mut i, "--from", inline, USAGE, PROG)?);
            }
            "--to" => {
                to = option_value(argv, &mut i, "--to", inline, USAGE, PROG)?;
            }
            "--format" => {
                let value = option_value(argv, &mut i, "--format", inline, USAGE, PROG)?;
                format = parse_choice(&value, &LINT_FORMATS, "--format", USAGE, PROG)?;
            }
            "--types" => {
                types = Some(option_value(argv, &mut i, "--types", inline, USAGE, PROG)?);
            }
            "--output" => {
                output = Some(option_value(argv, &mut i, "--output", inline, USAGE, PROG)?);
            }
            _ => {
                if !looks_like_option(tok) && repo_path.is_none() {
                    repo_path = Some(tok.clone());
                    i += 1;
                    continue;
                }
                extras.push(tok.clone());
                i += 1;
            }
        }
    }
    Ok(Action::Lint(LintOpts {
        repo_path: repo_path.unwrap_or_else(|| ".".to_string()),
        from_ref,
        to,
        format,
        types,
        output,
    }))
}

fn parse_version(argv: &[String], extras: &mut Vec<String>) -> Result<Action, CliError> {
    for tok in argv {
        if tok == "-h" || tok == "--help" {
            return Ok(Action::Help(VERSION_HELP));
        }
        extras.push(tok.clone());
    }
    let _ = VERSION_USAGE;
    Ok(Action::Version)
}

// --------------------------------------------------------------------------- commands

fn emit(text: &str, output: Option<&str>) -> Result<(), ChangelogError> {
    match output.filter(|s| !s.is_empty()) {
        Some(out) => {
            let path = Path::new(out);
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent).map_err(|err| {
                        ChangelogError(format!("cannot write {}: {}", out, strerror_only(&err)))
                    })?;
                }
            }
            std::fs::write(path, text.as_bytes()).map_err(|err| {
                ChangelogError(format!("cannot write {}: {}", out, strerror_only(&err)))
            })?;
            write_stderr(&format!("{}: wrote {}\n", PROG, out));
        }
        None => write_stdout(text),
    }
    Ok(())
}

/// Validate the repo and return (repo, to_sha, effective_from_ref, from_sha).
fn resolve_range(
    repo_arg: &str,
    from_ref: Option<&str>,
    to_ref: &str,
) -> Result<(String, String, Option<String>, Option<String>), ChangelogError> {
    ensure_repo(repo_arg)?;
    let repo_display = normalize_path_str(repo_arg);
    let repo = Path::new(&repo_display);
    let to_sha = resolve_ref(repo, to_ref)?;
    if let Some(from) = from_ref.filter(|s| !s.is_empty()) {
        let from_sha = resolve_ref(repo, from)?;
        return Ok((repo_display, to_sha, Some(from.to_string()), Some(from_sha)));
    }
    match previous_tag(repo, &to_sha) {
        Some(previous) => Ok((
            repo_display,
            to_sha,
            Some(previous.name),
            Some(previous.commit),
        )),
        None => Ok((repo_display, to_sha, None, None)),
    }
}

/// Return (display_version, tag) from --version or the tag pointing at --to.
fn resolve_version(
    requested: Option<&str>,
    repo: &Path,
    to_sha: &str,
    to_ref: &str,
) -> (Option<String>, Option<String>) {
    let tags = tags_at(repo, to_sha);
    let tag: Option<String> = if tags.iter().any(|t| t == to_ref) {
        Some(to_ref.to_string())
    } else if !tags.is_empty() {
        Some(tags[0].clone())
    } else {
        None
    };
    if let Some(req) = requested.filter(|s| !s.is_empty()) {
        return (display_version(Some(req)), tag);
    }
    if let Some(tag_name) = tag.clone() {
        return (Some(normalise_tag_version(&tag_name)), Some(tag_name));
    }
    (None, None)
}

fn build(
    repo_arg: &str,
    from_ref: Option<&str>,
    to_ref: &str,
    requested_version: Option<&str>,
    document: &str,
) -> Result<Changelog, ChangelogError> {
    let (repo_display, to_sha, effective_from_ref, from_sha) =
        resolve_range(repo_arg, from_ref, to_ref)?;
    let repo = Path::new(&repo_display);
    let commits = list_commits(repo, from_sha.as_deref(), &to_sha)?
        .iter()
        .map(parse_commit)
        .collect();
    let (version, tag) = resolve_version(requested_version, repo, &to_sha, to_ref);
    let link = github_link(repo);
    let compare_url = match (&link, &effective_from_ref) {
        (Some(link), Some(from)) => Some(link.compare_url(from, to_ref)),
        _ => None,
    };
    let repository_url = link.as_ref().map(|l| l.repository_url());
    let commit_url_template = link
        .as_ref()
        .map(|l| format!("{}/commit/{{sha}}", l.repository_url()));
    let date = commit_date(repo, &to_sha)?;
    Ok(build_changelog(
        commits,
        BuildChangelogParams {
            document: document.to_string(),
            repo: repo_arg.to_string(),
            from_ref: effective_from_ref,
            from_sha,
            to_ref: to_ref.to_string(),
            to_sha,
            version,
            tag,
            date,
            compare_url,
            repository_url,
            commit_url_template,
        },
    ))
}

fn cmd_document(opts: &DocumentOpts, document: &str) -> i32 {
    let changelog = match build(
        &opts.repo_path,
        opts.from_ref.as_deref(),
        &opts.to,
        opts.version.as_deref(),
        document,
    ) {
        Ok(changelog) => changelog,
        Err(err) => {
            write_stderr(&format!("{}: error: {}\n", PROG, err));
            return EXIT_ERROR;
        }
    };
    let text = match render_document(&changelog, &opts.format, &opts.group_by) {
        Ok(text) => text,
        Err(err) => {
            write_stderr(&format!("{}: error: {}\n", PROG, err));
            return EXIT_ERROR;
        }
    };
    if let Err(err) = emit(&text, opts.output.as_deref()) {
        write_stderr(&format!("{}: error: {}\n", PROG, err));
        return EXIT_ERROR;
    }
    0
}

fn cmd_lint(opts: &LintOpts) -> i32 {
    let result = (|| -> Result<bool, ChangelogError> {
        let (repo_display, to_sha, from_label, from_sha) =
            resolve_range(&opts.repo_path, opts.from_ref.as_deref(), &opts.to)?;
        let repo = Path::new(&repo_display);
        let commits: Vec<_> = list_commits(repo, from_sha.as_deref(), &to_sha)?
            .iter()
            .map(parse_commit)
            .collect();
        let allowed = parse_allowed_types(opts.types.as_deref());
        let result = lint_commits(commits, &allowed, from_label, opts.to.clone());
        let text = render_lint(&result, &opts.format);
        emit(&text, opts.output.as_deref())?;
        Ok(result.ok())
    })();
    match result {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(err) => {
            write_stderr(&format!("{}: error: {}\n", PROG, err));
            EXIT_ERROR
        }
    }
}

// --------------------------------------------------------------------------- entry point

pub fn run(argv: &[String]) -> i32 {
    let mut extras: Vec<String> = Vec::new();
    let mut index = 0usize;
    let mut subcommand: Option<&'static str> = None;
    while index < argv.len() {
        let tok = &argv[index];
        if tok == "-h" || tok == "--help" {
            write_stdout(TOP_HELP);
            return 0;
        }
        if tok == "--version" {
            write_stdout(&format!("{} {}\n", PROG, VERSION));
            return 0;
        }
        if tok.starts_with('-') && tok != "-" {
            extras.push(tok.clone());
            index += 1;
            continue;
        }
        match tok.as_str() {
            "generate" => {
                subcommand = Some("generate");
                index += 1;
                break;
            }
            "release-notes" => {
                subcommand = Some("release-notes");
                index += 1;
                break;
            }
            "lint" => {
                subcommand = Some("lint");
                index += 1;
                break;
            }
            "version" => {
                subcommand = Some("version");
                index += 1;
                break;
            }
            other => {
                let err = CliError {
                    usage: TOP_USAGE,
                    prog: PROG,
                    msg: format!(
                        "argument subcommand: invalid choice: {} (choose from generate, release-notes, lint, version)",
                        py_repr_str(other)
                    ),
                };
                return emit_error(&err);
            }
        }
    }

    let Some(subcommand) = subcommand else {
        let err = CliError {
            usage: TOP_USAGE,
            prog: PROG,
            msg: "the following arguments are required: subcommand".to_string(),
        };
        return emit_error(&err);
    };

    let rest = &argv[index..];
    let parsed = match subcommand {
        "generate" => parse_document(rest, &mut extras, "generate", GENERATE_HELP, GENERATE_USAGE),
        "release-notes" => parse_document(
            rest,
            &mut extras,
            "release-notes",
            RELEASE_NOTES_HELP,
            RELEASE_NOTES_USAGE,
        ),
        "lint" => parse_lint(rest, &mut extras),
        _ => parse_version(rest, &mut extras),
    };
    let action = match parsed {
        Ok(action) => action,
        Err(err) => return emit_error(&err),
    };
    if let Action::Help(text) = action {
        write_stdout(text);
        return 0;
    }
    if !extras.is_empty() {
        let err = CliError {
            usage: TOP_USAGE,
            prog: PROG,
            msg: format!("unrecognized arguments: {}", extras.join(" ")),
        };
        return emit_error(&err);
    }
    match action {
        Action::Generate(opts) => cmd_document(&opts, "changelog"),
        Action::ReleaseNotes(opts) => cmd_document(&opts, "release-notes"),
        Action::Lint(opts) => cmd_lint(&opts),
        Action::Version => {
            write_stdout(&format!("{} {}\n", PROG, VERSION));
            0
        }
        Action::Help(_) => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn option_detection() {
        assert!(looks_like_option("--from"));
        assert!(!looks_like_option("-"));
        assert!(!looks_like_option("-5"));
        assert!(!looks_like_option("repo"));
    }

    #[test]
    fn inline_values_split() {
        assert_eq!(split_inline("--to=HEAD"), ("--to", Some("HEAD")));
        assert_eq!(split_inline("--to"), ("--to", None));
    }
}
