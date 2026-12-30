//! changelog-from-git: Conventional Commits -> CHANGELOG.md / release notes, plus commit lint.
//!
//! Pure Rust rewrite (v0.2.0) of the v0.1.0 Python CLI; behaviour, messages and
//! rendered documents match the Python baseline.

pub const TOOL_NAME: &str = "changelog-from-git";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod cli;
pub mod commits;
pub mod errors;
pub mod gitio;
pub mod helptext;
pub mod json;
pub mod lint;
pub mod pytext;
pub mod render;
