use clap::{Parser, Subcommand};

mod catalog;
mod lint_ui;

#[derive(Parser)]
#[command(name = "xtask", about = "Repository maintenance tasks for VAG Flash")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Validate, build and sign the catalog.
    Catalog {
        #[command(subcommand)]
        command: catalog::Command,
    },
    /// Check UI sources and messages against the product rules.
    LintUi(lint_ui::Args),
}

fn main() -> anyhow::Result<()> {
    match Cli::parse().command {
        Command::Catalog { command } => catalog::run(command),
        Command::LintUi(args) => lint_ui::run(args),
    }
}
