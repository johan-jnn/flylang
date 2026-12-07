use crate::{
    interfaces::errors::raisable::LangRaisable, lexer::tokens::LangToken,
    utils::script::script_slice::LangScriptSlice,
};

pub struct UnexpectedTokenLexerError<'script> {
    pub slice: LangScriptSlice<'script>,
    pub token: LangToken,
}

impl<'script> LangRaisable<'script> for UnexpectedTokenLexerError<'script> {
    fn code(&self) -> i32 {
        1
    }
    fn details(&self) -> Option<String> {
        None
    }
    fn name() -> &'static str {
        "UnexpectedToken"
    }
    fn slice(&self) -> &LangScriptSlice<'script> {
        &self.slice
    }
}
