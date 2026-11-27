#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigmaos-lookerstudio", about = "Looker Studio report and datasource connector for SigmaOS")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("sigmaos-lookerstudio: no entries configured."),
        Commands::Status => println!("sigmaos-lookerstudio: ready."),
    }
}
