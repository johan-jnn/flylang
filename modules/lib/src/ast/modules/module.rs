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

#[derive(Debug, Clone)]
pub struct Module {
    pub content: String,
    pub exports: Vec<Exported>,
    pub imports: Vec<ModuleLocalized<Imported>>,
    pub defines: Vec<Definable>,
    pub main: Option<Function>,
}

#[derive(Debug, Clone)]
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
        let mut definable: Option<Definable> = None;
        if let ResultOf(expr) = node
            && let Expression::Definition(def) = expr.as_ref()
        {
            definable = Some(def.as_ref().clone());
        }

        // TODO -> Create an Export object if the definable is exported.

        if let Some(definition) = definable {
            self.defines.push(definition);
        }
    }
}
