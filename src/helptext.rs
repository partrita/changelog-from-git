//! Verbatim `--help` texts and usage lines (argparse wording from v0.1.0).

pub const TOP_USAGE: &str = "usage: changelog-from-git [-h] [--version]\n                          {generate,release-notes,lint,version} ...\n";

pub const TOP_HELP: &str = r#"usage: changelog-from-git [-h] [--version]
                          {generate,release-notes,lint,version} ...

Generate CHANGELOG.md drafts and GitHub release notes from Conventional
Commits, and lint commit messages.

positional arguments:
  {generate,release-notes,lint,version}
    generate            render a Keep a Changelog style CHANGELOG draft
    release-notes       render GitHub release notes for a version range
    lint                validate commit messages against Conventional Commits
    version             print the version

options:
  -h, --help            show this help message and exit
  --version             show program's version number and exit
"#;

pub const GENERATE_USAGE: &str = r#"usage: changelog-from-git generate [-h] [--from TAG] [--to REF]
                                   [--version VER]
                                   [--format {markdown,json,text}]
                                   [--group-by {type,scope}] [--output FILE]
                                   [REPO_PATH]
"#;

pub const GENERATE_HELP: &str = r#"usage: changelog-from-git generate [-h] [--from TAG] [--to REF]
                                   [--version VER]
                                   [--format {markdown,json,text}]
                                   [--group-by {type,scope}] [--output FILE]
                                   [REPO_PATH]

positional arguments:
  REPO_PATH             path to the git repository (default: .)

options:
  -h, --help            show this help message and exit
  --from TAG            start revision/tag, exclusive (default: most recent
                        tag before --to)
  --to REF              end revision/tag (default: HEAD)
  --version VER         version label for the heading (default: tag at --to,
                        else Unreleased)
  --format {markdown,json,text}
                        output format (default: markdown)
  --group-by {type,scope}
                        type = one section per type; scope = also add per-
                        scope subheadings (default: type)
  --output FILE         write the output to FILE instead of stdout
"#;

pub const RELEASE_NOTES_USAGE: &str = r#"usage: changelog-from-git release-notes [-h] [--from TAG] [--to REF]
                                        [--version VER]
                                        [--format {markdown,json,text}]
                                        [--group-by {type,scope}]
                                        [--output FILE]
                                        [REPO_PATH]
"#;

pub const RELEASE_NOTES_HELP: &str = r#"usage: changelog-from-git release-notes [-h] [--from TAG] [--to REF]
                                        [--version VER]
                                        [--format {markdown,json,text}]
                                        [--group-by {type,scope}]
                                        [--output FILE]
                                        [REPO_PATH]

positional arguments:
  REPO_PATH             path to the git repository (default: .)

options:
  -h, --help            show this help message and exit
  --from TAG            start revision/tag, exclusive (default: most recent
                        tag before --to)
  --to REF              end revision/tag (default: HEAD)
  --version VER         version label for the heading (default: tag at --to,
                        else Unreleased)
  --format {markdown,json,text}
                        output format (default: markdown)
  --group-by {type,scope}
                        type = one section per type; scope = also add per-
                        scope subheadings (default: type)
  --output FILE         write the output to FILE instead of stdout
"#;

pub const LINT_USAGE: &str = r#"usage: changelog-from-git lint [-h] [--from TAG] [--to REF]
                               [--format {text,json}] [--types LIST]
                               [--output FILE]
                               [REPO_PATH]
"#;

pub const LINT_HELP: &str = r#"usage: changelog-from-git lint [-h] [--from TAG] [--to REF]
                               [--format {text,json}] [--types LIST]
                               [--output FILE]
                               [REPO_PATH]

positional arguments:
  REPO_PATH             path to the git repository (default: .)

options:
  -h, --help            show this help message and exit
  --from TAG            start revision/tag, exclusive (default: most recent
                        tag before --to)
  --to REF              end revision/tag (default: HEAD)
  --format {text,json}  output format (default: text)
  --types LIST          comma-separated allowed types (default: feat,fix,perf,
                        refactor,docs,test,chore,build,ci,style,revert)
  --output FILE         write the report to FILE instead of stdout
"#;

pub const VERSION_USAGE: &str = "usage: changelog-from-git version [-h]\n";

pub const VERSION_HELP: &str = r#"usage: changelog-from-git version [-h]

options:
  -h, --help  show this help message and exit
"#;
