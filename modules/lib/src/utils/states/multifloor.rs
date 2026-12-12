use std::fmt::Debug;

#[derive(Debug, Clone)]
pub struct MultiFloor<T>
where
    T: Sized + Default,
{
    floors: Vec<T>,
}

impl<T: Sized + Default> MultiFloor<T> {
    pub fn new() -> Self {
        Self {
            floors: vec![T::default()],
        }
    }

    pub fn current(&self) -> &T {
        self.floors.last().expect("at least 1 floor")
    }
    pub fn current_mut(&mut self) -> &mut T {
        self.floors.last_mut().expect("at least 1 floor")
    }
    pub fn up(&mut self) {
        self.floors.push(T::default());
    }
    pub fn down(&mut self) {
        if self.floors.len() > 1 {
            self.floors.pop();
        }
    }
}
