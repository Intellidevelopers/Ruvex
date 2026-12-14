mod app;
mod cli;
mod feature;
mod terminal;
mod updater;

use clap::Parser;

#[tokio::main]
async fn main() {
    let args = cli::Cli::parse();
    let json = args.json;
    let verbose = args.verbose;
    if let Err(error) = app::run(args).await {
        if json {
            eprintln!("{}", serde_json::json!({"error": format!("{error:#}")}));
        } else if verbose {
            eprintln!("Error: {error:#}");
        } else {
            eprintln!("Error: {error:#}\nRun `ruvex --help` for usage.");
        }
        std::process::exit(1);
    }
}
