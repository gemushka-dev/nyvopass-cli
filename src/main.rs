use clap::{Parser, Subcommand};
use keyring::Entry;

use std::process;

const SERVICE_NAME: &str = "nyvopasscli-service-gemushka-dev";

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
    #[command(
        visible_alias = "s",
        after_help = "Examples:\n  nyvopass-cli save github ghp_xxxxxxxxxxxx\n  nyvopass-cli s postgres \"p@ssw0rd!\"\n"
    )]
    Save {
        key: String,
        value: String,
        #[arg(long, short)]
        force: bool,
    },
    #[command(
        visible_alias = "g",
        after_help = "Examples:\n  nyvopass-cli get github\n  nyvopass-cli g postgres\n"
    )]
    Get { key: String },
    #[command(
        visible_alias = "u",
        after_help = "Examples:\n  nyvopass-cli update github ghp_xxxxxxxxxxxy\n  nyvopass-cli u postgres \"p@ssw0rD!\"\n"
    )]
    Update { key: String, value: String },
    #[command(
        visible_alias = "d",
        after_help = "Examples:\n  nyvopass-cli delete github\n  nyvopass-cli d github\n"
    )]
    Delete { key: String },
}

fn main() {
    let cli = Cli::parse();

    match cli.commands {
        Commands::Save { key, value, force } => {
            let entry = get_entry(&key);
            if entry.get_password().is_ok() && !force {
                eprintln!("Error: key '{key}' already exists. Use 'update' to overwrite");
                process::exit(1);
            }

            if let Err(e) = entry.set_password(&value) {
                eprintln!("Failed to save '{}': {}", key, e);
                process::exit(1);
            }

            println!("Saved '{}' to OS keychain", key);
        }
        Commands::Get { key } => {
            let entry = get_entry(&key);
            match entry.get_password() {
                Ok(passoword) => println!("{}", passoword),
                Err(keyring::Error::NoEntry) => {
                    eprintln!("Error: key '{}' not found in OS keychain", key);
                    process::exit(1);
                }
                Err(e) => {
                    eprintln!("Failed to read '{}': {}", key, e);
                    process::exit(1);
                }
            }
        }
        Commands::Update { key, value } => {
            let entry = get_entry(&key);

            if let Err(keyring::Error::NoEntry) = entry.get_password() {
                eprintln!("Error: key '{}' not found in OS keychain", key);
                process::exit(1);
            }

            if let Err(e) = entry.set_password(&value) {
                eprintln!("Failed to update '{}': {}", key, e);
                process::exit(1);
            }

            println!("Updated '{}' in OS keychain", key)
        }
        Commands::Delete { key } => {
            let entry = get_entry(&key);
            match entry.delete_credential() {
                Ok(_) => println!("Deleted '{}' in OS keychain", key),
                Err(keyring::Error::NoEntry) => {
                    eprintln!("Error: key '{}' not found in OS keychain", key);
                    process::exit(1);
                }
                Err(e) => {
                    eprintln!("Failed to delete '{}': {}", key, e);
                    process::exit(1);
                }
            }
        }
    };
}

fn get_entry(key: &str) -> Entry {
    Entry::new(SERVICE_NAME, key).unwrap_or_else(|err| {
        eprintln!("Keyring initialization error: {}", err);
        process::exit(1)
    })
}
