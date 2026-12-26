use clap::{Args, Parser, Subcommand};

use crate::basic_redirect::init_parley;
mod basic_redirect;

#[derive(Debug, Parser)]
#[command(name = "Parley", author, version, about)]
struct ParleyCLI {
    #[command(subcommand)]
    cmds: Commands,
}

#[derive(Subcommand, Debug, Clone)]
enum Commands {
    /// Initialise Parley API Client in your project
    Init(InitCommand),
}

#[derive(Args, Debug, Clone)]
struct InitCommand {
    /// Provide a name for your API Project
    name: String,
    /// Re-Initialise new parley client and remove previous one
    #[arg(short, long)]
    force: bool,
}

fn main() {
    let parley_cli = ParleyCLI::parse();

    match parley_cli.cmds {
        Commands::Init(init) => {
            init_parley(init.name, init.force);
        }
    }
}
