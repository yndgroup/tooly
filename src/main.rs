use clap::Parser;

use crate::common::{Args, Cli, Commands, ToolyError};
mod common;
mod core;

type ToolyResult<T> = Result<T, ToolyError>;

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Asar { input, output } => {
            println!("input param: {}", input);
            println!("output parma: {:?}", output);
        }
        Commands::Unzip {
            input,
            output,
            password,
        } => {
            println!("input param: {}", input);
            println!("output parma: {}", output);
            println!("password: {:?}", password);
        }
    }
}
