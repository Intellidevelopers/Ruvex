use console::{style, Style};
use dialoguer::{theme::ColorfulTheme, Confirm, Input, Select};
use std::io::IsTerminal;

pub fn interactive(disabled: bool) -> bool {
    !disabled
        && !std::env::var("CI")
            .is_ok_and(|value| matches!(value.to_ascii_lowercase().as_str(), "true" | "1" | "yes"))
        && std::io::stdin().is_terminal()
        && std::io::stderr().is_terminal()
}
pub fn theme() -> ColorfulTheme {
    ColorfulTheme {
        prompt_prefix: style("?".to_owned()).for_stderr().cyan().bold(),
        success_prefix: style("✓".to_owned()).for_stderr().green(),
        success_suffix: style("→".to_owned()).for_stderr().dim(),
        active_item_prefix: style("›".to_owned()).for_stderr().cyan().bold(),
        active_item_style: Style::new().for_stderr().cyan().bold(),
        values_style: Style::new().for_stderr().green(),
        ..ColorfulTheme::default()
    }
}

pub fn banner(intro: bool) {
    const LOGO: &str = r#"
  ______   __    __  __      __  ________  __    __
 |  __  \ |  |  |  | \ \    / / |   _____| \ \  / /
 | |__| | |  |  |  |  \ \  / /  |  |___     \ \/ /
 |  _  /  |  |  |  |   \ \/ /   |   ___|    / /\ \
 | | \ \  |  |__|  |    \  /    |  |_____  / /  \ \
 |_|  \_\  \______/      \/     |________|/_/    \_\
"#;
    println!("{}", style(LOGO).cyan());
    println!(
        "{}",
        style(concat!("RUVEX ", env!("CARGO_PKG_VERSION")))
            .green()
            .bold()
    );
    println!("Built by {}", style("intellidevelopers").cyan());
    println!("{}", style("github.com/intellidevelopers").cyan());
    println!("Start building. Skip the boilerplate.");
    if intro {
        println!("Create a project from a local template or explore the public registry.");
        println!(
            "{}",
            style("Quick start  ruvex create express-api my-api --install").cyan()
        );
    }
    println!();
}
pub fn menu(items: &[&str]) -> anyhow::Result<usize> {
    Ok(Select::with_theme(&theme())
        .with_prompt("What would you like to do?")
        .items(items)
        .default(0)
        .interact()?)
}
pub fn input(prompt: &str, default: &str) -> anyhow::Result<String> {
    Ok(Input::with_theme(&theme())
        .with_prompt(prompt)
        .default(default.to_owned())
        .interact_text()?)
}
pub fn confirm(prompt: &str, default: bool) -> anyhow::Result<bool> {
    Ok(Confirm::with_theme(&theme())
        .with_prompt(prompt)
        .default(default)
        .interact()?)
}
