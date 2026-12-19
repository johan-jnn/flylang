use crate::ast::modules::{export::Export, module::LangModule};

pub struct Import<'module, 'nested> {
    pub module: &'module LangModule<'module, 'nested>,
    pub imported: Vec<&'module Export<'module, 'nested>>,
    pub wrapper: Option<String>,
}
