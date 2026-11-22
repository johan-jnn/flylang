use std::path::PathBuf;

use crate::flylang::ast::{
    definables::{Definable, function::Function},
    utils::{exported::Exported, imported::Imported, localizable::ModuleLocalized},
};

pub mod definables;
pub mod expressions;
pub mod literals;
pub mod operations;
pub mod statements;
pub mod utils;

pub struct Module {
    path: Option<PathBuf>,
    content: String,
    exports: Vec<Exported>,
    imports: Vec<ModuleLocalized<Imported>>,
    defines: Vec<Definable>,
    main: Option<Function>,
}
