use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "nyvopass-cli",
    version,
    about = "Fast CLI utility built in Rust 2024. Utility good for saving, getting and updating your passwords inside OS keychain"
)]
struct Cli {
    #[command(subcommand)]
    commands: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Save { key: String, value: String },
    Get { key: String },
    Update { key: String, value: String },
}

fn main() {}
