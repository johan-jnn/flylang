use std::{cmp::max, f32::consts::E};

use crate::{
    lexer::{
        chars_ranges::{DIGITS, WORD_BASE, is_in_range},
        tokens::{LangToken, ScriptToken},
    },
    utils::script::{errors::ScriptError, script::LangScript, script_slice::LangScriptSlice},
};

#[derive(Debug, Clone)]
pub struct LangParser<'script> {
    slice: [usize; 2],
    pub script: &'script dyn LangScript,
}

impl<'script> LangParser<'script> {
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
        let borned = max(amount, self.slice[1]);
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
    fn look_ahead(&self, amont: usize) -> String {
        self.script.src()[self.slice[1]..(self.slice[1] + amont)].to_string()
    }

    fn make(&self, token: LangToken) -> Result<ScriptToken<'script>, ScriptError> {
        Ok(ScriptToken {
            token,
            loc: LangScriptSlice::new(self.script, self.slice.clone())?,
        })
    }

    fn map(&self) -> Option<LangToken> {
        let value = &self.script.src()[self.slice[0]..self.slice[1]];
        if value.trim().is_empty() {
            return None;
        }

        let exact: Option<LangToken> = match value {
            "!" => Some(LangToken::Negation),
            _ => None,
        };

        if exact.is_some() {
            return exact;
        };

        if value.len() == 1 {
            let c = value.chars().next().unwrap();

            if is_in_range(&c, DIGITS) {
                return Some(LangToken::Digit);
            }

            if is_in_range(&c, WORD_BASE) {
                return Some(LangToken::Word);
            }
        }

        None
    }

    pub fn lexify(&mut self) -> Vec<ScriptToken<'script>> {
        self.reset();
        let mut result: Vec<ScriptToken<'script>> = vec![];
        let max = self.script.src().len();

        while self.slice[0] < max && self.slice[1] <= max {
            if let Some(token) = self.map() {
                let built = self.make(token.clone());

                if let Err(e) = built {
                    panic!("Unable to create token {:?}: {:?}.", token, e);
                }

                result.push(built.ok().unwrap());
                self.retreive();
            } else {
                self.forward();
            }
        }

        result
    }
}
