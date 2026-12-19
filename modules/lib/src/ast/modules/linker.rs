use crate::{
    ast::{leaf::LangAstLeaf, modules::module::LangModule},
    utils::script::slice::LangScriptSlice,
};

pub struct LangModuleLinker<'module, 'needs, AstLeaf: LangAstLeaf> {
    pub module: &'module LangModule<'module, 'needs>,
    pub slice: LangScriptSlice<'module>,
    pub leaf: AstLeaf,
}

impl<'module, 'needs, AstLeaf: LangAstLeaf> LangModuleLinker<'module, 'needs, AstLeaf> {}
