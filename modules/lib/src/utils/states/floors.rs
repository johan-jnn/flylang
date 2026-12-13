/// A building where each floor keeps its own value.
///
/// You always stand on a floor, and the ground floor always exists. `up()` adds a new
/// floor with a fresh `T::default()` value, and `down()` removes the current floor. It never
/// goes below the ground floor. `current()` and `current_mut()` access the value of the floor
/// you're on.
///
/// The lexer uses it to count open parentheses separately on each string template level.
/// Entering `&(` goes up a floor, so a `)` closes the template only when the
/// current floor has no parentheses left open.
#[derive(Debug, Clone)]
pub struct Floors<T>
where
    T: Sized + Default,
{
    floors: Vec<T>,
}

impl<T: Sized + Default> Floors<T> {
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
