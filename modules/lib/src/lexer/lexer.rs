use std::{
    cmp::{max, min},
    f32::consts::E,
};

use crate::{
    lexer::{
        chars_ranges::{DIGITS, WORD_BASE, WORD_NOT_FIRST, is_in_range},
        tokens::{LangToken, ScriptToken},
    },
    utils::script::{errors::ScriptError, script::LangScript, script_slice::LangScriptSlice},
};

#[derive(Debug, Clone)]
pub struct LangLexer<'script> {
    slice: [usize; 2],
    pub script: &'script dyn LangScript,
}

impl<'script> LangLexer<'script> {
    pub fn new(script: &'script dyn LangScript) -> Self {
        Self {
            slice: [0, 0],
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
        self.script.src()[self.slice[0]..self.slice[1]].to_string()
    }
    fn look_ahead(&self, amount: usize) -> String {
        let borned = min(amount, self.script.src().len() - self.slice[1]);

        self.script.src()[self.slice[1]..(self.slice[1] + borned)].to_string()
    }

    fn make(&self, token: LangToken) -> Result<ScriptToken<'script>, ScriptError> {
        Ok(ScriptToken {
            token,
            loc: LangScriptSlice::new(self.script, self.slice.clone())?,
        })
    }

    fn map_for_digit(&mut self) -> Option<LangToken> {
        let dump = self.dump();

        if dump.len() != 1 {
            return None;
        }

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
                    return None;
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
        let dump = self.dump();

        if dump.len() != 1 {
            return None;
        }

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
            "from" => Some(LangToken::From),
            "in" => Some(LangToken::In),
            _ => Some(LangToken::Word),
        }
    }

    fn map(&mut self, last_token: Option<LangToken>) -> Option<LangToken> {
        let value = self.dump();
        if value.trim().is_empty() {
            if !value.is_empty() {
                // Blank character
                self.retreive();
            }

            return None;
        }

        let exact: Option<LangToken> = match value.as_str() {
            "!" => Some(LangToken::Negation),
            ":" => {
                let is_const = self.look_ahead(1) == ":";

                if is_const {
                    self.increase();
                }

                Some(LangToken::VarDeclaration(is_const))
            }
            "=" => Some(LangToken::Negation),
            "&" => Some(LangToken::Negation),
            "?" => Some(LangToken::Negation),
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
            "(" => Some(LangToken::BlockOpen),
            ")" => Some(LangToken::BlockClose),
            "," => Some(LangToken::ArgSeparator),
            "." => {
                let is_float_token = last_token.is_none_or(|t| {
                    !matches!(
                        t,
                        LangToken::Word | LangToken::BlockClose | LangToken::ObjectClose
                    )
                });

                if is_float_token {
                    self.map_for_digit()
                } else {
                    Some(LangToken::PropAccess)
                }
            }
            "\"" => Some(LangToken::StringToggle),
            "'" => Some(LangToken::CharToggler),
            ";" => Some(LangToken::Eoi),
            _ => None,
        };

        if exact.is_some() {
            return exact;
        };

        if value.len() == 1 {
            return self.map_for_digit().or_else(|| self.map_for_word());
        }

        None
    }

    pub fn lexify(&mut self) -> Vec<ScriptToken<'script>> {
        self.reset();
        let mut result: Vec<ScriptToken<'script>> = vec![];
        let max = self.script.src().len();

        while self.slice[0] < max && self.slice[1] <= max {
            if let Some(token) = self.map(result.iter().last().map(|t| t.token.clone())) {
                let built = self.make(token.clone());

                if let Err(e) = built {
                    panic!("Unable to create token {:?}: {:?}.", token, e);
                }

                result.push(built.ok().unwrap());
                self.retreive();
            } else {
                self.increase();
            }
        }

        result
    }
}
