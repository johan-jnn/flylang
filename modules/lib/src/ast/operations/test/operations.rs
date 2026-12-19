use crate::ast::interfaces::node::LangAstNode;

#[derive(Debug, Clone)]
pub enum TestOperations {
    And,
    Or,
    Xor,

    Equal,
    Different,
    Less,
    LessEq,
    Greater,
    GreaterEq,
}

impl LangAstNode<'_> for TestOperations {}
