use crate::ast::interfaces::node::LangAstNode;

#[derive(Debug, Clone)]
pub enum ClassItemVisibility {
    Public(),
    Protected(),
    Private(),
}

#[derive(Debug, Clone)]
pub struct Visibility<V> {
    pub visibility: ClassItemVisibility,
    pub element: V,
}

impl LangAstNode for ClassItemVisibility {}
impl<V: LangAstNode> LangAstNode for Visibility<V> {}
