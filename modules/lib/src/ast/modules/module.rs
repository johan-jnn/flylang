use std::mem::take;

use crate::{
    ast::{
        EntrypointNode,
        definables::{Definable, function::Function},
        expressions::Expression,
        modules::{
            export::Export, exported::Exported, import::Import, imported::Imported,
            localizable::ModuleLocalized, signature::ModuleSignature,
        },
        statements::Statement::ResultOf,
    },
    utils::script::script::LangScript,
};

pub struct Module {
    pub content: String,
    pub exports: Vec<Exported>,
    pub imports: Vec<ModuleLocalized<Imported>>,
    pub defines: Vec<Definable>,
    pub main: Option<Function>,
}

pub struct LangModule<'this: 'others, 'others> {
    pub script: &'this dyn LangScript,
    pub defines: Vec<Definable>,
    pub imports: Vec<Import<'others, 'others>>,
    pub exports: Vec<Export<'this, 'others>>,
}

impl LangModule<'_, '_> {
    pub fn signature(&self) -> ModuleSignature {
        ModuleSignature::from(self)
    }

    pub fn place(&mut self, node: EntrypointNode) {
        let definable: Option<Definable> = None;
        if let ResultOf(expr) = node
            && let Expression::Definition(def) = expr.as_ref()
        {
            let definable = def.as_ref().clone();
        }
    }
}
