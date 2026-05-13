use clap::Parser;

use crate::cli::Cli;

pub fn run() {
    let cli = Cli::parse();
    let format = cli.format;

    match crate::command::execute(cli).and_then(|result| {
        crate::output::render(&result, format).map_err(crate::command::CliError::Core)
    }) {
        Ok(text) => println!("{text}"),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
    }
}
