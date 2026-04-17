use anyhow::Result;
use clap::{Parser, Subcommand};

mod commands;
mod output;

#[derive(Parser)]
#[command(name = "vt-codex")]
#[command(about = "User-mode client for vt-codex driver", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Target {
        #[arg(long)]
        pid: Option<u32>,
        #[arg(long)]
        name: Option<String>,
    },
    Read {
        #[arg(long)]
        pid: u32,
        #[arg(long)]
        address: u64,
        #[arg(long, default_value_t = 64)]
        size: u32,
    },
    Write {
        #[arg(long)]
        pid: u32,
        #[arg(long)]
        address: u64,
        #[arg(long, help = "Hex bytes string, e.g. \"90 90 90 90\"")]
        data: String,
        #[arg(long, default_value_t = false)]
        restore: bool,
    },
    Status,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Target { pid, name } => commands::target::run(pid, name),
        Commands::Read { pid, address, size } => commands::read::run(pid, address, size),
        Commands::Write {
            pid,
            address,
            data,
            restore,
        } => commands::write::run(pid, address, data, restore),
        Commands::Status => commands::status::run(),
    }
}
