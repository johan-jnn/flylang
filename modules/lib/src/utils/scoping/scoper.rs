use crate::utils::scoping::scopes::Scope;

#[derive(Debug, Clone)]
pub struct Scoper(Vec<Scope>);

impl Scoper {
    const ROOT: Scope = Scope::Module;

    pub fn new() -> Self {
        Self(vec![])
    }

    fn vec(&self) -> &Vec<Scope> {
        &self.0
    }

    pub fn current(&self) -> &Scope {
        self.vec().last().unwrap_or(&Self::ROOT)
    }

    pub fn is_in(&self, scope: &Scope) -> bool {
        if scope == &Self::ROOT {
            true
        } else {
            self.vec().contains(scope)
        }
    }

    pub fn enter(&mut self, scope: Scope) {
        if scope == Self::ROOT {
            panic!("You cannot entering the root scope '{:?}'.", &Self::ROOT);
        }

        self.0.push(scope);
    }

    pub fn quit(&mut self) -> Scope {
        self.0.pop().unwrap_or(Self::ROOT.clone())
    }
}
