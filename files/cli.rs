//! Minimal command-line interface for the Minitool Movie Maker 7 helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Minitool Movie Maker 7 v1.7.11 - Windows helper\n\
     \n\
     USAGE:\n\
         minitool-movie-maker-7-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Minitool Movie Maker 7\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Minitool Movie Maker 7 and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
