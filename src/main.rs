use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rlc", version, about = "Daily LeetCode practice in Rust with AI review")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Fetch today's LeetCode daily problem and scaffold a cargo project.
    Fetch,
    /// Review your solution for today's problem using the configured agent harness.
    Review {
        /// Override which problem directory to review (defaults to current).
        #[arg(long)]
        date: Option<String>,
    },
    /// Print streak, tag coverage, difficulty mix, and timing trends.
    Status,
    /// Print the current profile as JSON.
    Profile,
    /// Print the path to today's (or most recent) problem directory.
    Today,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Fetch => rlc::shell::commands::fetch::run(),
        Command::Review { date } => rlc::shell::commands::review::run(date.as_deref()),
        Command::Status => rlc::shell::commands::status::run(),
        Command::Profile => rlc::shell::commands::profile::run(),
        Command::Today => rlc::shell::commands::today::run(),
    }
}
