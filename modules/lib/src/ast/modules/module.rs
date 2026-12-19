use crate::{
    ast::{
        EntrypointNode,
        definables::Definable,
        expressions::Expression,
        modules::{export::Export, import::Import, signature::ModuleSignature},
        statements::Statement::ResultOf,
    },
    utils::script::script::LangScript,
};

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

    #[cfg(feature = "parser")]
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
