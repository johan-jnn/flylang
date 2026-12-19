use crate::ast::{definables::Definable, modules::module::LangModule};

#[derive(Debug, Clone)]
pub struct Export<'module, 'needs> {
    pub from: &'module LangModule<'module, 'needs>,
    pub object: &'module Definable,
    pub named: Option<String>,
}
