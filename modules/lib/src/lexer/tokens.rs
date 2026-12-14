use crate::utils::script::slice::LangScriptSlice;

#[derive(Debug, Clone)]
pub enum LangToken {
    Word,
    True,
    False,
    Nil,

    Fn,
    /// `true` if is a constant definition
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
    Literal,
    StrTemplateBegin,
    StrTemplateEnd,

    ModifierBegin,
    ModifierEnd,

    Negation,

    Equal,
    /// `true` if is lower or equal
    Lower(bool),
    /// `true` if is higher or equal
    Higher(bool),

    While,
    Until,
    Each,

    ObjectOpen,
    ObjectClose,

    BlockOpen,
    BlockClose,

    Scope,

    Plus,
    Minus,
    Multiply,
    Divide,
    Power,
    Modulo,
    EuclDivide,

    And,
    Or,
    Xor,

    Integer,
    Float,

    PropAccess,
    ArgSeparator,

    // "End-Of-Instruction"
    Eoi,

    // A token that is not built-in mapped
    Unmapped,
}

impl LangToken {
    pub fn is_bool_operation(&self) -> bool {
        matches!(
            self,
            LangToken::And
                | LangToken::Xor
                | LangToken::Or
                | LangToken::Equal
                | LangToken::Lower(_)
                | LangToken::Higher(_)
                | LangToken::Negation
        )
    }
    pub fn is_calc_operation(&self) -> bool {
        matches!(
            self,
            LangToken::Plus
                | LangToken::Minus
                | LangToken::Power
                | LangToken::Multiply
                | LangToken::Divide
                | LangToken::Modulo
                | LangToken::EuclDivide
        )
    }
    pub fn is_operation(&self) -> bool {
        self.is_bool_operation() || self.is_calc_operation()
    }
    pub fn is_number(&self) -> bool {
        matches!(self, LangToken::Integer | LangToken::Float)
    }
    pub fn has_properties(&self) -> bool {
        matches!(
            self,
            LangToken::Word | LangToken::BlockClose | LangToken::ObjectClose
        ) || self.is_number()
    }
}

#[derive(Debug, Clone)]
pub struct ScriptToken<'a> {
    pub token: LangToken,
    pub loc: LangScriptSlice<'a>,
}
