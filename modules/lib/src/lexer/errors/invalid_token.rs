use crate::{
    interfaces::errors::raisable::LangRaisable, utils::script::script_slice::LangScriptSlice,
};

pub struct InvalidTokenLexerError<'script> {
    pub slice: LangScriptSlice<'script>,
}

impl<'script> LangRaisable<'script> for InvalidTokenLexerError<'script> {
    fn code(&self) -> i32 {
        1
    }
    fn details(&self) -> Option<String> {
        Some(format!("{} is not a valid token.", self.slice.src()))
    }
    fn name() -> &'static str {
        "InvalidToken"
    }
    fn slice(&self) -> &LangScriptSlice<'script> {
        &self.slice
    }
}
