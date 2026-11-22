use crate::flylang::ast::operations::{
    calc::Calc, call::Call, read::Read, ternary::TernaryTest, test::Test,
};

pub mod calc;
pub mod call;
pub mod read;
pub mod ternary;
pub mod test;

pub enum Operation {
    Call(Box<Call>),
    Read(Box<Read>),
    Calc(Box<Calc>),
    Test(Box<Test>),
    Ternary(Box<TernaryTest>),
}
