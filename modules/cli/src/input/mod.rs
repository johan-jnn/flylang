use clap::Parser;

use crate::input::commands::LangCliCommands;

pub mod commands;

/// Flylang parser.
/// Use this CLI to execute or compile flylang code.
#[derive(Debug, Clone, Parser)]
#[command(version, about, verbatim_doc_comment, author)]
pub struct LangCli {
    /// The language's behavior file to use.
    /// Default to <entrypoint_directory>/flylang.toml (or the global's one).
    /// Must be a .toml file
    #[arg(long, short, required = false)]
    pub behavior_file: Option<String>,

    #[command(subcommand)]
    pub command: LangCliCommands,
}
