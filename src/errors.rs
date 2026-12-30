//! Error types for changelog-from-git.

/// Fatal, user-facing error. The CLI reports it and exits with code 2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangelogError(pub String);

impl std::fmt::Display for ChangelogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ChangelogError {}
