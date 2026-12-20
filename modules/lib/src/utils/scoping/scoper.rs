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

    fn vec_mut(&mut self) -> &mut Vec<Scope> {
        &mut self.0
    }

    pub fn current(&self) -> &Scope {
        self.vec().last().unwrap_or(&Self::ROOT)
    }

    pub fn contains(&self, scope: &Scope) -> bool {
        if scope == &Self::ROOT {
            true
        } else {
            self.vec().contains(scope)
        }
    }

    pub fn any(&self, predicate: impl Fn(&Scope) -> bool) -> bool {
        self.vec().iter().any(predicate)
    }

    pub fn depth(&self) -> usize {
        self.vec().len()
    }

    pub fn enter(&mut self, scope: Scope) {
        if scope == Self::ROOT {
            panic!("You cannot entering the root scope ('{:?}').", &Self::ROOT);
        }

        self.vec_mut().push(scope);
    }

    pub fn quit(&mut self) -> Scope {
        self.vec_mut().pop().unwrap_or(Self::ROOT.clone())
    }

    pub fn quit_if(&mut self, predicate: impl Fn(&Scope) -> bool) -> Option<Scope> {
        if predicate(self.current()) {
            Some(self.quit())
        } else {
            None
        }
    }
}
