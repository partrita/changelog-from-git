use std::process::ExitCode;

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let code = changelog_from_git::cli::run(&argv);
    ExitCode::from(code as u8)
}
