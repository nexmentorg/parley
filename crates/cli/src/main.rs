use clap::{Args, Parser, Subcommand};
mod basic;
mod requests;

// the main tree of clap cli
#[derive(Debug, Parser)]
#[command(name = "Parley", author, version, about)]
struct ParleyCLI {
    #[command(subcommand)]
    cmds: Commands,
}

// the list of subcommands
#[derive(Subcommand, Debug, Clone)]
enum Commands {
    /// Initialise Parley API Client in your project
    Init(InitCommand),
    /// Inspect the response of a URL
    Inspect(InspectCommand),
}

// arguments for init command
#[derive(Args, Debug, Clone)]
struct InitCommand {
    /// Provide a name for your API Project
    name: String,
    /// Re-Initialise new parley client and remove previous one
    #[arg(short, long)]
    force: bool,
}

// argument for inspect command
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

// this two fn just checks if you have used parley correctly or not
fn param(s: &str) -> Result<(String, String), String> {
    let (k, v) = s.split_once('=').ok_or("expected key=value")?;
    Ok((k.into(), v.into()))
}

fn header(s: &str) -> Result<(String, String), String> {
    let (k, v) = s.split_once(':').ok_or("expected Name: Value")?;
    Ok((k.trim().into(), v.trim().into()))
}

// and this is the main fn just starting everything
#[tokio::main]
async fn main() {
    let parley_cli = ParleyCLI::parse();

    match parley_cli.cmds {
        Commands::Init(init) => {
            basic::init::init_parley(init.name, init.force);
        }
        Commands::Inspect(cmd) => {
            requests::inspect::inspect_url(cmd.url, cmd.params, cmd.headers).await;
        }
    }
}
