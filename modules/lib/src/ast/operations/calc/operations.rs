use crate::ast::interfaces::node::LangAstNode;

#[derive(Debug, Clone)]
pub enum CalcOperations {
    Sum,
    Sub,
    Div,
    Mul,

    EuclDiv,
    EuclRest,

    BinAnd,
    BinOr,
    BinXor,

    BinShiftLeft,
    BinShiftRight,
}

impl LangAstNode<'_> for CalcOperations {}
