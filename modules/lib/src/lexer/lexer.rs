use std::cmp::max;

use crate::{lexer::tokens::ScriptToken, utils::script::script::LangScript};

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

    pub fn lexify(&mut self) -> Vec<ScriptToken<'script>> {
        self.reset();
        let mut result: Vec<ScriptToken<'script>> = vec![];

        while self.slice[0] < self.script.src().len() {
            self.forward();
        }

        result
    }
}
