use crate::utils::script::script_slice::LangScriptSlice;

#[derive(Debug, Clone)]
pub enum LangToken {
    Word,

    Fn,
    VarDeclaration(bool),
    Cs,
    If,
    Else,
    Kind,
    Use,
    From,
    In,
    Return,
    Pass,
    Stop,

    StringToggle,
    CharToggler,

    Negation,

    Equal,
    LowerThan,
    GreaterThan,

    CommentToggle,
    LineCommentTrigger,

    While,
    Until,
    Each,

    ObjectOpen,
    ObjectClose,

    BlockOpen,
    BlockClose,

    ScopeDeclaration,

    Plus,
    Minus,
    Multiply,
    Divide,
    Power,

    And,
    Or,
    Xor,

    Digit,
}

pub struct ScriptToken<'a> {
    pub token: LangToken,
    pub loc: LangScriptSlice<'a>,
}
