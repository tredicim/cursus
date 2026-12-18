use std::env;
use std::process::ExitCode;

use clap::{CommandFactory, Parser};
use cursus_cli::{Cli, EXIT_USAGE, ErrorBody, ErrorEnvelope, run};

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => return usage_error(&error),
    };
    let json = cli.json;
    let command = cli.command.name();

    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            if json {
                let envelope = err.envelope(command);
                match serde_json::to_string(&envelope) {
                    Ok(body) => println!("{body}"),
                    Err(_) => eprintln!("error: {err}"),
                }
            } else {
                eprintln!("error: {err}");
            }

            ExitCode::from(err.exit_code())
        }
    }
}

/// Report a command line that could not be parsed. With `--json` the error is
/// an envelope on stdout like every other failure; otherwise clap prints its
/// usual message. `--help` and `--version` are not errors and keep clap's output.
fn usage_error(error: &clap::Error) -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    if !error.use_stderr() || !args.iter().any(|arg| arg == "--json") {
        error.exit();
    }

    // The parser may have failed before finding the subcommand, so fall back to
    // the program name.
    let command = Cli::command()
        .get_subcommands()
        .map(|subcommand| subcommand.get_name().to_owned())
        .find(|name| args.contains(name))
        .unwrap_or_else(|| "cursus".to_owned());

    let envelope = ErrorEnvelope {
        ok: false,
        command: &command,
        error: ErrorBody {
            code: "usage_error",
            message: error.to_string().trim_end().to_owned(),
            details: None,
        },
    };

    match serde_json::to_string(&envelope) {
        Ok(body) => println!("{body}"),
        Err(_) => eprintln!("error: {error}"),
    }

    ExitCode::from(EXIT_USAGE)
}
