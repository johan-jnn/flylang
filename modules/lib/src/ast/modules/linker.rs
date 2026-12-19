use crate::{
    ast::{interfaces::node::LangAstNode, modules::module::LangModule},
    utils::script::slice::LangScriptSlice,
};

#[derive(Debug, Clone)]
pub struct LangModuleLinker<'module, 'needs, Node: LangAstNode> {
    pub module: &'module LangModule<'module, 'needs>,
    pub slice: LangScriptSlice<'module>,
    pub leaf: Node,
}

impl<'module, 'needs, Node: LangAstNode> LangModuleLinker<'module, 'needs, Node> {}
