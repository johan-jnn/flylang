use std::cmp::min;

use crate::{
    lexer::{
        chars_ranges::{DIGITS, WORD_BASE, WORD_NOT_FIRST, is_in_range},
        chars_sequences::{STRING_CHAR_TOGGLER, STRING_TEMPLATE_OPENNER, STRING_TOGGLER},
        tokens::tokens::LangToken,
        tokens::wrappers::{ScriptToken, TokenizedScript},
    },
    utils::{
        script::{errors::ScriptError, script::LangScript, slice::LangScriptSlice},
        states::{floors::Floors, room::Room},
    },
};

#[derive(Debug, Clone)]
pub struct LangLexer<'script> {
    slice: [usize; 2],
    literal: Room,
    /// The "bool" is to know if the floor has been openned by a modifier block
    blocks: Floors<(usize, bool)>,
    pub script: &'script dyn LangScript,
}

impl<'script> LangLexer<'script> {
    pub fn new(script: &'script dyn LangScript) -> Self {
        Self {
            slice: [0, 0],
            literal: Room::new(),
            blocks: Floors::new(),
            script,
        }
    }

    fn increase(&mut self) {
        self.increase_by(1);
    }
    fn increase_by(&mut self, amount: usize) {
        self.slice[1] += amount;
    }
    fn decrease(&mut self) {
        self.decrease_by(1);
    }
    fn decrease_by(&mut self, amount: usize) {
        let borned = min(amount, self.slice[1]);
        self.slice[1] -= borned;
    }
    fn forward(&mut self) {
        self.forward_by(1);
    }
    fn forward_by(&mut self, amount: usize) {
        self.slice[0] += amount;
        self.slice[1] += amount;
    }
    fn retreive(&mut self) {
        self.slice[0] = self.slice[1]
    }
    fn reset(&mut self) {
        self.slice = [0, 0]
    }

    fn dump(&self) -> String {
        LangScriptSlice::new(self.script, self.slice)
            .expect("valid slice indexes")
            .content()
    }
    fn len(&self) -> usize {
        self.slice[1] - self.slice[0]
    }
    fn look_ahead(&self, amount: usize) -> String {
        let borned = min(amount, self.script.chars().len() - self.slice[1]);

        LangScriptSlice::new(self.script, [self.slice[1], self.slice[1] + borned])
            .expect("valid slice indexes")
            .content()
    }

    fn make(&self, token: LangToken) -> Result<ScriptToken<'script>, ScriptError> {
        Ok(ScriptToken {
            token,
            loc: LangScriptSlice::new(self.script, self.slice.clone())?,
        })
    }

    fn map_for_digit(&mut self) -> Option<LangToken> {
        if self.len() != 1 {
            return None;
        }

        let dump = self.dump();

        let mut is_float = matches!(dump.as_str(), ".");
        let mut must_exist = is_float;

        {
            let must_be_digit = if is_float {
                self.look_ahead(1).chars().next().unwrap_or('\0')
            } else {
                dump.chars().next().unwrap()
            };

            if !is_in_range(&must_be_digit, DIGITS) {
                return None;
            }
        }

        loop {
            let next = self.look_ahead(1);
            if next.is_empty() || matches!(next.as_str(), ";") {
                if must_exist {
                    return None;
                }

                break;
            }

            if next == "." {
                if is_float {
                    break;
                }

                is_float = true;
                must_exist = true;
                self.increase();
                continue;
            }

            if is_in_range(&next.chars().next().unwrap(), DIGITS) {
                self.increase();
                must_exist = false;
                continue;
            }

            if must_exist {
                return None;
            }

            break;
        }

        Some(if is_float {
            LangToken::Float
        } else {
            LangToken::Integer
        })
    }

    fn map_for_word(&mut self) -> Option<LangToken> {
        if self.len() != 1 {
            return None;
        }

        let dump = self.dump();

        if !is_in_range(&dump.chars().next().unwrap(), WORD_BASE) {
            return None;
        }

        loop {
            if let Some(next_c) = &self.look_ahead(1).chars().next() {
                if !(is_in_range(next_c, WORD_BASE) || is_in_range(next_c, WORD_NOT_FIRST)) {
                    break;
                }

                self.increase();
            } else {
                break;
            }
        }

        while is_in_range(
            &self.look_ahead(1).chars().next().unwrap_or('\0'),
            WORD_NOT_FIRST,
        ) {
            self.increase();
        }

        match self.dump().as_str() {
            "return" => Some(LangToken::Return),
            "pass" => Some(LangToken::Pass),
            "stop" => Some(LangToken::Stop),
            "fn" => Some(LangToken::Fn),
            "cs" => Some(LangToken::Cs),

            "use" => Some(LangToken::Use),
            "from" => Some(LangToken::From),
            "in" => Some(LangToken::In),

            "kind" => Some(LangToken::Kind),

            "if" => Some(LangToken::If),
            "else" => Some(LangToken::Else),

            "while" => Some(LangToken::While),
            "until" => Some(LangToken::Until),
            "each" => Some(LangToken::Each),

            "true" | "yes" => Some(LangToken::True),
            "false" | "no" => Some(LangToken::False),
            "nil" => Some(LangToken::Nil),

            _ => Some(LangToken::Word),
        }
    }

    fn map_for_literal(&mut self) -> Option<LangToken> {
        let max = self.script.chars().len();

        loop {
            match self.look_ahead(1).as_str() {
                "" | STRING_TOGGLER | STRING_CHAR_TOGGLER => {
                    break;
                }
                "\\" => {
                    self.increase();
                    if !self.look_ahead(1).is_empty() {
                        self.increase();
                    }

                    continue;
                }
                _ => {}
            };

            if matches!(self.look_ahead(2).as_str(), STRING_TEMPLATE_OPENNER) {
                break;
            }

            self.increase();

            if self.slice[1] >= max {
                break;
            }
        }

        if self.dump().is_empty() {
            None
        } else {
            Some(LangToken::Literal)
        }
    }

    fn map(&mut self, last_token: Option<LangToken>) -> Option<LangToken> {
        let dump = self.dump();

        // 2 literals cannot be followed
        let map_literal = self.literal.is_inside()
            && !matches!(dump.as_str(), STRING_TOGGLER | STRING_CHAR_TOGGLER)
            && !matches!(
                (dump.clone() + &self.look_ahead(1)).as_str(),
                STRING_TEMPLATE_OPENNER
            )
            && last_token
                .as_ref()
                .is_none_or(|t| !matches!(t, LangToken::Literal));

        if map_literal {
            return self.map_for_literal();
        }

        if self.len() == 0 {
            return None;
        }

        if self.len() == 1 && dump.chars().next().unwrap().is_whitespace() {
            // Increase the slice till the end of the script or the next non-blank token
            let limit = self.script.chars().len();
            let mut spaces = self.slice[1];

            while spaces < limit && self.script.chars()[spaces].is_ascii_whitespace() {
                spaces += 1;
            }

            self.slice = [spaces, spaces];

            return None;
        }

        let exact: Option<LangToken> = match dump.as_str() {
            "!" => Some(LangToken::Negation),
            ":" => {
                let is_const = self.look_ahead(1) == ":";

                if is_const {
                    self.increase();
                }

                Some(LangToken::VarDeclaration(is_const))
            }
            "=" => Some(LangToken::Equal),
            "#" => {
                if self.look_ahead(1) == "(" {
                    self.increase();
                    self.blocks.up();
                    self.blocks.current_mut().1 = true;

                    Some(LangToken::ModifierBegin)
                } else {
                    None
                }
            }
            "<" => {
                if self.look_ahead(1) == "=" {
                    self.increase();
                    Some(LangToken::Lower(true))
                } else {
                    Some(LangToken::Lower(false))
                }
            }
            ">" => {
                if self.look_ahead(1) == "=" {
                    self.increase();
                    Some(LangToken::Higher(true))
                } else {
                    Some(LangToken::Higher(false))
                }
            }
            "&" => {
                if self.literal.is_inside() && self.look_ahead(1) == "(" {
                    self.increase();
                    self.blocks.up();
                    self.literal.go_outside();
                    Some(LangToken::StrTemplateBegin)
                } else {
                    Some(LangToken::And)
                }
            }
            "?" => Some(LangToken::Or),
            "+" => Some(LangToken::Plus),
            "-" => Some(LangToken::Minus),
            "*" => {
                if self.look_ahead(1) == "*" {
                    self.increase();
                    Some(LangToken::Power)
                } else {
                    Some(LangToken::Multiply)
                }
            }
            "%" => Some(LangToken::Modulo),
            "~" => Some(LangToken::Xor),
            "/" => {
                if self.look_ahead(1) == "/" {
                    self.increase();
                    Some(LangToken::EuclDivide)
                } else {
                    Some(LangToken::Divide)
                }
            }
            "{" => Some(LangToken::ObjectOpen),
            "}" => Some(LangToken::ObjectClose),
            "(" => {
                self.blocks.current_mut().0 += 1;
                Some(LangToken::BlockOpen)
            }
            ")" => {
                if self.blocks.current().0 > 0 {
                    self.blocks.current_mut().0 -= 1;
                } else if self.blocks.current().1 {
                    self.blocks.down();
                    return Some(LangToken::ModifierEnd);
                } else if self.literal.is_recurcively_outside() {
                    self.blocks.down();
                    self.literal.leave_outside();
                    return Some(LangToken::StrTemplateEnd);
                }

                Some(LangToken::BlockClose)
            }
            "," => Some(LangToken::ArgSeparator),
            "." => {
                let is_float_token = last_token.is_none_or(|t| !t.has_properties());

                if is_float_token {
                    let mapped = self.map_for_digit();
                    if mapped.is_some() {
                        return mapped;
                    }

                    // If the float token is None, then the syntax is invalid, and the parser will surely raise an error.
                    self.slice[1] = self.slice[0] + 1;
                }
                Some(LangToken::PropAccess)
            }
            STRING_TOGGLER | STRING_CHAR_TOGGLER => {
                if self.literal.is_inside() {
                    self.literal.exit_inside();
                } else {
                    self.literal.enter_inside();
                }

                Some(if dump == STRING_TOGGLER {
                    LangToken::StringToggle
                } else {
                    LangToken::CharToggler
                })
            }
            ";" => Some(LangToken::Eoi),
            "|" => {
                let end_by = if self.look_ahead(1) == "|" { '\n' } else { '|' };
                let max = self.script.chars().len();
                self.increase();

                while !(self.dump().ends_with(end_by) || self.slice[1] >= max) {
                    self.increase();
                }

                self.retreive();
                return None;
            }
            "@" => {
                /*
                    This is a bit special :
                    We check if the next token is a word, and if so we merge the "@" and the word as "Scope".
                    If it's not, we simply revert back to the current slice position and it will probably be lexified as "Unmapped".
                */
                if self.look_ahead(1).len() == 1 {
                    let slice_dump = self.slice.clone();
                    self.forward();

                    let word = self.map_for_word();
                    self.slice[0] = slice_dump[0];

                    if word.is_some() {
                        return Some(LangToken::Scope);
                    }

                    self.slice = slice_dump;
                }

                None
            }
            _ => None,
        };

        if exact.is_some() {
            return exact;
        };

        if dump.chars().count() == 1 {
            let mapped = self.map_for_digit().or_else(|| self.map_for_word());
            if mapped.is_some() {
                return mapped;
            }
        }

        Some(LangToken::Unmapped)
    }

    pub fn lexify(&mut self) -> TokenizedScript<'script> {
        self.reset();
        let mut tokens: Vec<ScriptToken<'script>> = vec![];
        let max = self.script.chars().len();

        while self.slice[0] < max && self.slice[1] <= max {
            if let Some(token) = self.map(tokens.iter().last().map(|t| t.token.clone())) {
                let built = self.make(token.clone());

                if let Err(e) = built {
                    panic!("Unable to create token {:?}: {:?}.", token, e);
                }

                tokens.push(built.ok().unwrap());
                self.retreive();
            } else {
                self.increase();
            }
        }

        // In a successful scenario, the slice's start index is the length of the input script
        // This should never appen
        if self.slice[0] != max {
            panic!(
                "Lexing error : invalid final slice ({:?} - {}).",
                self.slice, max
            );
        }

        TokenizedScript {
            script: self.script,
            tokens,
        }
    }
}
