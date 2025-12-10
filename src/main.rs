use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf; // Added

mod cli;

use crate::cli::keypair::{KeypairCommand, handle_keypair_command};

// Added default_home_dir function
fn default_home_dir() -> PathBuf {
    dirs::home_dir()
        .map(|mut path| {
            path.push(".my-cli-tool");
            path
        })
        .expect("Failed to get home directory and construct default path")
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    // Added --home argument
    #[arg(long, help = "애플리케이션 홈 디렉터리 경로", value_name = "PATH", default_value_os_t = default_home_dir())]
    home: PathBuf,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// keypair 관련 명령어
    Keypair(KeypairCommand),
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Cli::parse();

    match args.command {
        Commands::Keypair(keypair_command) => {
            // Modified to pass args.home
            handle_keypair_command(keypair_command, args.home).await?;
        }
    }

    Ok(())
}
