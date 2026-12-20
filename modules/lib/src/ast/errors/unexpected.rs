use crate::{lexer::tokens::wrappers::ScriptToken, utils::errors::script::LangScriptError};

pub struct UnexpectedToken<'token, 'script>(pub &'token ScriptToken<'script>);

impl<'script> Into<LangScriptError<'script>> for UnexpectedToken<'_, 'script> {
    fn into(self) -> LangScriptError<'script> {
        LangScriptError {
            slice: self.0.loc.clone(),
            name: "UnexpectedToken",
            code: 1,
            description: None,
            details: Some(format!(
                "The token '{}' was unexpected.",
                self.0.loc.content()
            )),
        }
    }
}
