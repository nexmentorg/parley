use clap::{Args, Parser, Subcommand};

use crate::basic_cmd::{init_parley, inspect_url};
mod basic_cmd;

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
    /// Inspect the response of a URL
    Inspect(InspectCommand),
}

#[derive(Args, Debug, Clone)]
struct InitCommand {
    /// Provide a name for your API Project
    name: String,
    /// Re-Initialise new parley client and remove previous one
    #[arg(short, long)]
    force: bool,
}

#[derive(Args, Debug, Clone)]
struct InspectCommand {
    /// URL to inspect
    url: String,
    /// Query param as key=value (repeatable)
    #[arg(short = 'P', long, value_parser = param)]
    params: Vec<(String, String)>,
    /// Header as "Name: Value" (repeatable)
    #[arg(short = 'H', long, value_parser = header)]
    headers: Vec<(String, String)>,
}

fn param(s: &str) -> Result<(String, String), String> {
    let (k, v) = s.split_once('=').ok_or("expected key=value")?;
    Ok((k.into(), v.into()))
}

fn header(s: &str) -> Result<(String, String), String> {
    let (k, v) = s.split_once(':').ok_or("expected Name: Value")?;
    Ok((k.trim().into(), v.trim().into()))
}

#[tokio::main]
async fn main() {
    let parley_cli = ParleyCLI::parse();

    match parley_cli.cmds {
        Commands::Init(init) => {
            init_parley(init.name, init.force);
        }
        Commands::Inspect(cmd) => {
            inspect_url(cmd.url, cmd.params, cmd.headers).await;
        }
    }
}
