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

impl LangAstNode<'_> for ClassItemVisibility {}
impl<'item, V: LangAstNode<'item>> LangAstNode<'item> for Visibility<V> {}
