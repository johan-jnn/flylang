use crate::ast::interfaces::node::LangAstNode;
use crate::ast::operations::{
    calc::Calc, call::Call, read::Read, ternary::TernaryTest, test::Test,
};

pub mod calc;
pub mod call;
pub mod read;
pub mod ternary;
pub mod test;

#[derive(Debug, Clone)]
pub enum Operation {
    Call(Box<Call>),
    Read(Box<Read>),
    Calc(Box<Calc>),
    Test(Box<Test>),
    Ternary(Box<TernaryTest>),
}

impl LangAstNode<'_> for Operation {}
