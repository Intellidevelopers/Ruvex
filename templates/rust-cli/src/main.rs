use std::process::ExitCode;

mod commands;
mod greeting;
use greeting::greeting;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let first = args.first().map(String::as_str).unwrap_or("world");
    if matches!(first, "-h" | "--help") {
        println!("Usage: {{ project_name }} [NAME | COMMAND [NAME]]");
        for (name, _) in commands::COMMANDS {
            println!("  {name}");
        }
        return ExitCode::SUCCESS;
    }
    let result = match commands::COMMANDS.iter().find(|(name, _)| *name == first) {
        Some((_, run)) => run(&args[1..]),
        None => greeting(first),
    };
    match result {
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
