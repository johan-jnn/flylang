use crate::{
    ast::{interfaces::node::LangAstNode, modules::module::LangModule},
    utils::script::slice::LangScriptSlice,
};

#[derive(Debug, Clone)]
pub struct LangModuleSourcer<'module, 'needs, Node: LangAstNode<'module>> {
    pub module: &'module LangModule<'module, 'needs>,
    pub slice: LangScriptSlice<'module>,
    pub node: Node,
}

impl<'module, 'needs, Node: LangAstNode<'module>> LangModuleSourcer<'module, 'needs, Node> {}
