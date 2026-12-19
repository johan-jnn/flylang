use crate::{
    lexer::tokens::tokens::LangToken,
    utils::script::{script::LangScript, slice::LangScriptSlice},
};

#[derive(Debug, Clone)]
pub struct ScriptToken<'script> {
    pub token: LangToken,
    pub loc: LangScriptSlice<'script>,
}

#[derive(Debug, Clone)]
pub struct TokenizedScript<'script> {
    pub script: &'script dyn LangScript,
    pub tokens: Vec<ScriptToken<'script>>,
}
