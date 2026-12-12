use std::process::ExitCode;

mod greeting;
use greeting::greeting;

fn main() -> ExitCode {
    let name = std::env::args().nth(1).unwrap_or_else(|| "world".into());
    match greeting(&name) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{{ project_name }}: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn greets_and_trims() {
        assert_eq!(greeting(" Ada "), Ok("Hello, Ada!".into()));
    }
    #[test]
    fn rejects_empty_name() {
        assert!(greeting("  ").is_err());
    }
}
