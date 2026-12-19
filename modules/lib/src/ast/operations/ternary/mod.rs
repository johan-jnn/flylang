use crate::ast::expressions::Expression;
use crate::ast::interfaces::node::LangAstNode;

#[derive(Debug, Clone)]
pub struct TernaryTest {
    pub test: Expression,
    pub positive: Expression,
    pub negative: Expression,
}

impl LangAstNode<'_> for TernaryTest {}
