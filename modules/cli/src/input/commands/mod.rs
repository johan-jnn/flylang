use clap::Parser;

use crate::input::commands::{parser::LangCliParser, pkg::LangCliPkg};

pub mod parser;
pub mod pkg;

#[derive(Parser, Clone, Debug)]
pub enum LangCliCommands {
    /// Parse a flylang code file
    #[command()]
    Exec {
        /// The .fly file to parse (default to 'entry.fly')
        entrypoint: Option<String>,

        /// The parser's name to use.
        /// Depending on the selected parser, you may have to pass additionnal arguments.
        /// See `flylang parser list` to view the available parsers
        #[arg(short, long, default_value = "flylang-interpreter")]
        compiler: Option<String>,
    },

    /// Package manager system
    #[command()]
    Pkg {
        #[command(subcommand)]
        action: LangCliPkg,
    },

    /// Manage the flylang's parsers
    #[command()]
    Parser {
        #[command(subcommand)]
        action: LangCliParser,

        /// Overwrite the default parsers' location
        #[arg(short, long)]
        directory: Option<String>,
    },

    /// Show the current behaviors of flylang
    #[command()]
    Behavior {},
}
