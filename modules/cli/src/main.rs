use std::path::PathBuf;

use clap::Parser;
use lib::{
    ast::modules::{module::LangModule, repository::ModuleRepository},
    flylang::Flylang,
    utils::script::vendors::{builtin::BuiltinLangScript, file::FileLangScript},
};

use crate::input::{LangCli, commands::LangCliCommands};

mod input;

fn main() {
    let input = LangCli::parse();

    match input.command {
        LangCliCommands::Exec {
            entrypoint,
            compiler,
        } => {
            let mut script =
                FileLangScript::new(PathBuf::from(entrypoint.unwrap_or("main.fly".into())));
            let mut modules = Flylang::repository();

            script.read();

            let module;
            {
                let borrowed = &mut modules;
                module = Flylang::parse_script(&script, borrowed);
            }

            modules.save(module);

            dbg!(modules);
        }
        command => {
            dbg!(command);
        }
    };
}
