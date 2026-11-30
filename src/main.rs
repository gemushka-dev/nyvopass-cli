use clap::{Parser, Subcommand};
use keyring::Entry;

const SERVICE_NAME: &str = "CUSTOM_SERVICE_NAME";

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

fn main() {
    let cli = Cli::parse();

    match cli.commands {
        Commands::Save { key, value } => match Entry::new(SERVICE_NAME, &key) {
            Ok(entry) => {
                let _ = entry.set_password(&value);
            }
            Err(_) => {
                println!("Error occured. Maybe you do not have enough rules:(");
            }
        },
        Commands::Get { key } => match Entry::new(SERVICE_NAME, &key) {
            Ok(entry) => match entry.get_password() {
                Ok(password) => println!("Please do not show password: {}", password),
                Err(_) => println!("Error occured. Maybe you do not have enough rules:("),
            },
            Err(_) => {
                println!("Error occured. Maybe you do not have enough rules:(");
            }
        },
        Commands::Update { key, value } => match Entry::new(SERVICE_NAME, &key) {
            Ok(entry) => {
                let _ = entry.set_password(&value);
            }
            Err(_) => {
                println!("Error occured. Maybe you do not have enough rules:(");
            }
        },
    };
}
